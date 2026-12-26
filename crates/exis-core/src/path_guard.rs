use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Component, Path, PathBuf};

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PathInspection {
    pub path: String,
    pub exists: bool,
    pub is_symlink: bool,
    pub symlink_target: Option<String>,
    pub size_bytes: u64,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct ValidatedTarget {
    pub path: PathBuf,
    pub matched_root: PathBuf,
    pub is_symlink: bool,
    pub link_target: Option<PathBuf>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub enum PathGuardError {
    EmptyPath,
    RelativePath,
    TraversalDetected,
    WildcardForbidden,
    ControlCharForbidden,
    RootItselfForbidden,
    OutsideAllowlist,
    SymlinkEscapeDetected,
    TargetNotFound,
    Io(String),
}

impl std::fmt::Display for PathGuardError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        match self {
            Self::EmptyPath => write!(f, "Boş dosya yolu reddedildi."),
            Self::RelativePath => write!(f, "Göreli dosya yolu reddedildi; tam yol zorunludur."),
            Self::TraversalDetected => {
                write!(f, "Yol kaçışı ('..') güvenlik nedeniyle engellendi.")
            }
            Self::WildcardForbidden => {
                write!(f, "Joker karakter (*, ?, []) içeren yol reddedildi.")
            }
            Self::ControlCharForbidden => write!(f, "Kontrol karakteri içeren yol reddedildi."),
            Self::RootItselfForbidden => {
                write!(f, "İzinli kök dizinin kendisi doğrudan silinemez.")
            }
            Self::OutsideAllowlist => {
                write!(
                    f,
                    "Hedef yol izinli model dizinlerinin dışında kaldığı için reddedildi."
                )
            }
            Self::SymlinkEscapeDetected => {
                write!(
                    f,
                    "Üst dizinde izinli kök dışına kaçan sembolik bağ tespit edildi."
                )
            }
            Self::TargetNotFound => write!(f, "Hedef dosya veya klasör bulunamadı."),
            Self::Io(e) => write!(f, "Dosya yolu doğrulanamadı: {e}"),
        }
    }
}

/// Fail-closed allowlist guard enforcing canonical paths, zero `../` traversal,
/// zero glob wildcards, and zero symlink-escape deletion outside allowlisted roots.
#[derive(Clone, Debug)]
pub struct PathGuard {
    allowed_roots: Vec<PathBuf>,
}

impl PathGuard {
    /// Builds a guard from candidate allowlisted root directories.
    /// Rejects filesystem root `/` automatically.
    pub fn new<I, P>(roots: I) -> Self
    where
        I: IntoIterator<Item = P>,
        P: AsRef<Path>,
    {
        let mut allowed = Vec::new();
        for r in roots {
            let p = r.as_ref();
            if p == Path::new("/") {
                continue;
            }
            if let Ok(canon) = fs::canonicalize(p) {
                if canon != Path::new("/") && !allowed.contains(&canon) {
                    allowed.push(canon);
                }
            }
        }
        Self {
            allowed_roots: allowed,
        }
    }

    pub fn allowed_roots(&self) -> &[PathBuf] {
        &self.allowed_roots
    }

    /// Validates a target path before deletion or Reveal-in-Finder.
    ///
    /// - Rejects relative paths, `..`, `*`/`?`/`[`, control chars, and root directories themselves.
    /// - For a symlink target (such as Hugging Face `snapshots/<rev>/<file>`), validates that the
    ///   symlink's parent directory canonicalizes strictly inside an allowlisted root WITHOUT
    ///   following the symlink itself (so deleting the symlink never follows into or out of blobs).
    /// - For a regular file or directory, validates that `canonicalize(target)` is strictly inside
    ///   an allowlisted root and no intermediate component escapes via symlink.
    pub fn validate_target(&self, target: &Path) -> Result<ValidatedTarget, PathGuardError> {
        let raw = target.to_string_lossy();
        if raw.trim().is_empty() {
            return Err(PathGuardError::EmptyPath);
        }
        if raw.chars().any(|c| c.is_control()) {
            return Err(PathGuardError::ControlCharForbidden);
        }
        if raw.contains('*') || raw.contains('?') || raw.contains('[') || raw.contains(']') {
            return Err(PathGuardError::WildcardForbidden);
        }
        if !target.is_absolute() {
            return Err(PathGuardError::RelativePath);
        }
        for comp in target.components() {
            if matches!(comp, Component::ParentDir) {
                return Err(PathGuardError::TraversalDetected);
            }
        }

        let meta = fs::symlink_metadata(target).map_err(|_| PathGuardError::TargetNotFound)?;
        let is_symlink = meta.file_type().is_symlink();

        if is_symlink {
            let parent = target.parent().ok_or(PathGuardError::OutsideAllowlist)?;
            let canon_parent = fs::canonicalize(parent)
                .map_err(|e| PathGuardError::Io(format!("parent canonicalize: {e}")))?;
            let matched = self
                .allowed_roots
                .iter()
                .find(|root| canon_parent.starts_with(root))
                .cloned()
                .ok_or(PathGuardError::OutsideAllowlist)?;
            let file_name = target.file_name().ok_or(PathGuardError::OutsideAllowlist)?;
            let safe_link_path = canon_parent.join(file_name);
            if safe_link_path == matched {
                return Err(PathGuardError::RootItselfForbidden);
            }
            let link_target = fs::read_link(target).ok();
            return Ok(ValidatedTarget {
                path: safe_link_path,
                matched_root: matched,
                is_symlink: true,
                link_target,
            });
        }

        let canon = fs::canonicalize(target)
            .map_err(|e| PathGuardError::Io(format!("target canonicalize: {e}")))?;
        let matched = self
            .allowed_roots
            .iter()
            .find(|root| canon.starts_with(root))
            .cloned()
            .ok_or(PathGuardError::OutsideAllowlist)?;
        if canon == matched {
            return Err(PathGuardError::RootItselfForbidden);
        }

        // Verify the lexical parent chain doesn't traverse a symlink pointing outside allowlist
        if let Some(parent) = target.parent() {
            let canon_parent = fs::canonicalize(parent)
                .map_err(|e| PathGuardError::Io(format!("parent canonicalize: {e}")))?;
            if !canon_parent.starts_with(&matched) {
                return Err(PathGuardError::SymlinkEscapeDetected);
            }
        }

        Ok(ValidatedTarget {
            path: canon,
            matched_root: matched,
            is_symlink: false,
            link_target: None,
        })
    }
}

/// Read-only inspection showing real path, symlink status, resolved target (`Link -> Target`), and size.
pub fn inspect_path(path: &Path) -> PathInspection {
    let path_str = path.to_string_lossy().to_string();
    let Ok(meta) = fs::symlink_metadata(path) else {
        return PathInspection {
            path: path_str,
            exists: false,
            is_symlink: false,
            symlink_target: None,
            size_bytes: 0,
        };
    };
    let is_symlink = meta.file_type().is_symlink();
    let symlink_target = if is_symlink {
        fs::read_link(path).ok().map(|t| {
            if t.is_relative() {
                path.parent()
                    .and_then(|p| fs::canonicalize(p.join(&t)).ok())
                    .unwrap_or(t)
                    .to_string_lossy()
                    .to_string()
            } else {
                t.to_string_lossy().to_string()
            }
        })
    } else {
        None
    };
    let size_bytes = if is_symlink {
        fs::metadata(path).map(|m| m.len()).unwrap_or(0)
    } else {
        meta.len()
    };
    PathInspection {
        path: path_str,
        exists: true,
        is_symlink,
        symlink_target,
        size_bytes,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn temp_dir(label: &str) -> PathBuf {
        let dir =
            std::env::temp_dir().join(format!("exis-path-guard-{}-{}", label, std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        fs::create_dir_all(&dir).expect("create temp test dir");
        dir
    }

    #[test]
    fn allows_valid_file_inside_allowlisted_root() {
        let root = temp_dir("allow");
        let file = root.join("model.gguf");
        fs::write(&file, b"GGUF").expect("write file");

        let guard = PathGuard::new([&root]);
        let res = guard.validate_target(&file).expect("should allow");
        assert!(!res.is_symlink);
        assert!(res.path.ends_with("model.gguf"));

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn rejects_traversal_wildcards_relative_and_root_itself() {
        let root = temp_dir("rejects");
        let file = root.join("a.gguf");
        fs::write(&file, b"GGUF").expect("write");
        let guard = PathGuard::new([&root]);

        assert_eq!(
            guard.validate_target(Path::new("")),
            Err(PathGuardError::EmptyPath)
        );
        assert_eq!(
            guard.validate_target(Path::new("relative/model.gguf")),
            Err(PathGuardError::RelativePath)
        );
        assert_eq!(
            guard.validate_target(&root.join("../etc/passwd")),
            Err(PathGuardError::TraversalDetected)
        );
        assert_eq!(
            guard.validate_target(&root.join("*.gguf")),
            Err(PathGuardError::WildcardForbidden)
        );
        assert_eq!(
            guard.validate_target(&root),
            Err(PathGuardError::RootItselfForbidden)
        );

        let _ = fs::remove_dir_all(&root);
    }

    #[test]
    fn blocks_outside_allowlist_and_symlink_dir_escape() {
        let root = temp_dir("escape-root");
        let outside = temp_dir("escape-outside");
        let secret = outside.join("important.txt");
        fs::write(&secret, b"keep").expect("write outside");

        let guard = PathGuard::new([&root]);
        assert_eq!(
            guard.validate_target(&secret),
            Err(PathGuardError::OutsideAllowlist)
        );

        #[cfg(unix)]
        {
            // Directory symlink inside root pointing outside root -> accessing file through it MUST fail
            let dir_link = root.join("sneaky_dir");
            std::os::unix::fs::symlink(&outside, &dir_link).expect("symlink dir");
            let via_escape = dir_link.join("important.txt");
            assert_eq!(
                guard.validate_target(&via_escape),
                Err(PathGuardError::OutsideAllowlist)
            );

            // File symlink inside root pointing to a blob -> validate_target marks is_symlink=true
            // so caller unlinks ONLY the symlink itself and NEVER follows it into outside target
            let file_link = root.join("snapshot-link.safetensors");
            std::os::unix::fs::symlink(&secret, &file_link).expect("symlink file");
            let v = guard
                .validate_target(&file_link)
                .expect("unlinking symlink inside root is safe");
            assert!(v.is_symlink);
            assert_eq!(v.link_target.as_deref(), Some(secret.as_path()));
        }

        let _ = fs::remove_dir_all(&root);
        let _ = fs::remove_dir_all(&outside);
    }
}
