use exis_core::thermal::{classify_legacy_helper_meta, LegacyHelperAudit};
use std::fs;
use std::path::Path;

pub const HELPER_INSTALL_PATH: &str = "/Library/Application Support/EXIS/exis-fan-helper";

pub fn audit_legacy_fan_helper_at(path: &Path) -> LegacyHelperAudit {
    let path_str = path.to_string_lossy().to_string();
    let Ok(meta) = fs::symlink_metadata(path) else {
        return LegacyHelperAudit {
            present: false,
            path: path_str,
            is_symlink: false,
            is_regular_file: false,
            owner_uid: None,
            group_gid: None,
            mode_octal: None,
            is_setuid: false,
            parent_dir_safe: false,
            can_restore_auto: false,
            status_code: "none".into(),
        };
    };

    let ft = meta.file_type();
    let is_symlink = ft.is_symlink();
    let is_regular_file = ft.is_file();

    #[cfg(unix)]
    let (owner_uid, group_gid, mode_bits, mode_octal, parent_dir_safe) = {
        use std::os::unix::fs::MetadataExt;
        let perm = meta.mode() & 0o7777;
        let parent_ok = path
            .parent()
            .and_then(|d| fs::symlink_metadata(d).ok())
            .map(|m| {
                m.file_type().is_dir()
                    && !m.file_type().is_symlink()
                    && m.uid() == 0
                    && (m.mode() & 0o022) == 0
            })
            .unwrap_or(false);
        (
            Some(meta.uid()),
            Some(meta.gid()),
            Some(perm),
            Some(format!("{perm:04o}")),
            parent_ok,
        )
    };

    #[cfg(not(unix))]
    let (owner_uid, group_gid, mode_bits, mode_octal, parent_dir_safe) =
        (None, None, None, None, false);

    let (is_setuid, can_restore_auto, status_code) = classify_legacy_helper_meta(
        is_symlink,
        is_regular_file,
        owner_uid,
        mode_bits,
        parent_dir_safe,
    );

    LegacyHelperAudit {
        present: true,
        path: path_str,
        is_symlink,
        is_regular_file,
        owner_uid,
        group_gid,
        mode_octal,
        is_setuid,
        parent_dir_safe,
        can_restore_auto,
        status_code: status_code.into(),
    }
}

pub fn audit_legacy_fan_helper() -> LegacyHelperAudit {
    audit_legacy_fan_helper_at(Path::new(HELPER_INSTALL_PATH))
}
