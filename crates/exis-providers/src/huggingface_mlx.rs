use crate::gguf::{inspect_hf_config_json, is_valid_safetensors_file};
use crate::trait_def::ModelProvider;
use crate::types::{
    file_mtime_epoch, DeleteOutcome, ModelArchMetadata, ModelFileEntry, ModelState,
    NormalizedModel, ProviderKind, ProviderStatus,
};
use exis_core::path_guard::{inspect_path, PathGuard};
use exis_core::ref_count::{BlobRefGraph, DeleteMode, DeletePlan, ModelBlobRef};
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Clone, Debug)]
pub struct HuggingFaceMlxProvider {
    hf_hub_root: PathBuf,
    mlx_extra_roots: Vec<PathBuf>,
}

type HfScanInfo = HashMap<String, (PathBuf, Option<String>, Option<ModelArchMetadata>)>;

impl HuggingFaceMlxProvider {
    pub fn default_local() -> Self {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        let hf_hub_root = std::env::var_os("HF_HUB_CACHE")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| home.join(".cache").join("huggingface").join("hub"));
        let mlx_extra_roots = vec![home.join(".mlx"), home.join("Models").join("mlx")];
        Self {
            hf_hub_root,
            mlx_extra_roots,
        }
    }

    pub fn with_roots(hf_hub_root: PathBuf, mlx_extra_roots: Vec<PathBuf>) -> Self {
        Self {
            hf_hub_root,
            mlx_extra_roots,
        }
    }

    fn scan_all(&self) -> (BlobRefGraph, HfScanInfo) {
        let mut graph = BlobRefGraph::new();
        let mut info_map = HashMap::new();

        // 1. Hugging Face Hub cache: ~/.cache/huggingface/hub/models--<org>--<repo>
        // Explicitly separates `snapshots/<rev>/...` symlinks from real `blobs/<hash>` targets!
        if self.hf_hub_root.is_dir() {
            if let Ok(entries) = fs::read_dir(&self.hf_hub_root) {
                for entry in entries.flatten() {
                    let repo_dir = entry.path();
                    let Some(fname) = repo_dir.file_name().and_then(|n| n.to_str()) else {
                        continue;
                    };
                    if !fname.starts_with("models--") || !repo_dir.is_dir() {
                        continue;
                    }
                    let model_id = fname.trim_start_matches("models--").replace("--", "/");
                    let mut refs = Vec::new();
                    let mut seen_blobs: BTreeSet<PathBuf> = BTreeSet::new();
                    let mut config_meta: Option<ModelArchMetadata> = None;
                    let mut first_symlink_target: Option<String> = None;

                    let snapshots_dir = repo_dir.join("snapshots");
                    if snapshots_dir.is_dir() {
                        for item in WalkDir::new(&snapshots_dir)
                            .max_depth(4)
                            .follow_links(false)
                            .into_iter()
                            .flatten()
                        {
                            let p = item.path();
                            let Ok(meta) = fs::symlink_metadata(p) else {
                                continue;
                            };
                            if meta.file_type().is_dir() {
                                continue;
                            }
                            let is_link = meta.file_type().is_symlink();
                            let target = if is_link {
                                fs::read_link(p).ok().map(|raw_t| {
                                    if raw_t.is_relative() {
                                        p.parent()
                                            .and_then(|par| fs::canonicalize(par.join(&raw_t)).ok())
                                            .unwrap_or(raw_t)
                                    } else {
                                        raw_t
                                    }
                                })
                            } else {
                                None
                            };
                            if config_meta.is_none()
                                && p.file_name().and_then(|n| n.to_str()) == Some("config.json")
                            {
                                let cfg_path = target.as_deref().unwrap_or(p);
                                config_meta = inspect_hf_config_json(cfg_path);
                            }
                            if is_link {
                                if first_symlink_target.is_none() {
                                    first_symlink_target =
                                        target.as_ref().map(|t| t.to_string_lossy().to_string());
                                }
                                refs.push(ModelBlobRef {
                                    path: p.to_path_buf(),
                                    size_bytes: 0,
                                    is_shared_blob: false,
                                    is_symlink: true,
                                    symlink_target: target.clone(),
                                });
                                if let Some(blob) = target {
                                    if seen_blobs.insert(blob.clone()) {
                                        let sz = fs::metadata(&blob).map(|m| m.len()).unwrap_or(0);
                                        refs.push(ModelBlobRef {
                                            path: blob,
                                            size_bytes: sz,
                                            is_shared_blob: true,
                                            is_symlink: false,
                                            symlink_target: None,
                                        });
                                    }
                                }
                            } else {
                                let sz = meta.len();
                                refs.push(ModelBlobRef {
                                    path: p.to_path_buf(),
                                    size_bytes: sz,
                                    is_shared_blob: false,
                                    is_symlink: false,
                                    symlink_target: None,
                                });
                            }
                        }
                    }

                    // Also include unreferenced blobs/refs inside this repo's directory
                    let blobs_dir = repo_dir.join("blobs");
                    if blobs_dir.is_dir() {
                        for item in WalkDir::new(&blobs_dir)
                            .max_depth(2)
                            .follow_links(false)
                            .into_iter()
                            .flatten()
                        {
                            if !item.file_type().is_file() {
                                continue;
                            }
                            let bp = fs::canonicalize(item.path())
                                .unwrap_or_else(|_| item.path().to_path_buf());
                            if seen_blobs.insert(bp.clone()) {
                                let sz = fs::metadata(&bp).map(|m| m.len()).unwrap_or(0);
                                refs.push(ModelBlobRef {
                                    path: bp,
                                    size_bytes: sz,
                                    is_shared_blob: true,
                                    is_symlink: false,
                                    symlink_target: None,
                                });
                            }
                        }
                    }

                    if !refs.is_empty() {
                        graph.register_model(model_id.clone(), refs);
                        info_map.insert(model_id, (repo_dir, first_symlink_target, config_meta));
                    }
                }
            }
        }

        // 2. Standalone MLX model directories (`config.json` + verified `.safetensors`)
        for root in &self.mlx_extra_roots {
            if !root.is_dir() {
                continue;
            }
            for entry in WalkDir::new(root)
                .max_depth(3)
                .follow_links(false)
                .into_iter()
                .flatten()
            {
                if entry.file_type().is_file() && entry.file_name().to_str() == Some("config.json")
                {
                    let Some(dir) = entry.path().parent() else {
                        continue;
                    };
                    let Some(meta) = inspect_hf_config_json(entry.path()) else {
                        continue;
                    };
                    let mut valid_st = false;
                    let mut refs = Vec::new();
                    for f in WalkDir::new(dir)
                        .max_depth(2)
                        .follow_links(false)
                        .into_iter()
                        .flatten()
                    {
                        if !f.file_type().is_file() {
                            continue;
                        }
                        if f.path()
                            .extension()
                            .and_then(|e| e.to_str())
                            .is_some_and(|e| e.eq_ignore_ascii_case("safetensors"))
                            && is_valid_safetensors_file(f.path())
                        {
                            valid_st = true;
                        }
                        let sz = fs::metadata(f.path()).map(|m| m.len()).unwrap_or(0);
                        refs.push(ModelBlobRef {
                            path: f.path().to_path_buf(),
                            size_bytes: sz,
                            is_shared_blob: false,
                            is_symlink: false,
                            symlink_target: None,
                        });
                    }
                    if !valid_st {
                        continue;
                    }
                    let id = format!(
                        "mlx/{}",
                        dir.strip_prefix(root).unwrap_or(dir).to_string_lossy()
                    );
                    info_map.entry(id.clone()).or_insert_with(|| {
                        graph.register_model(id, refs);
                        (dir.to_path_buf(), None, Some(meta))
                    });
                }
            }
        }

        (graph, info_map)
    }
}

impl ModelProvider for HuggingFaceMlxProvider {
    fn kind(&self) -> ProviderKind {
        ProviderKind::MlxHuggingFace
    }

    fn detect(&self) -> ProviderStatus {
        let roots = self.allowlisted_roots();
        ProviderStatus {
            provider: ProviderKind::MlxHuggingFace,
            label: "MLX / Hugging Face".into(),
            detected: !roots.is_empty(),
            api_reachable: false,
            root_paths: roots
                .iter()
                .map(|p| p.to_string_lossy().to_string())
                .collect(),
            detail: if roots.is_empty() {
                "Önbellek dizini algılanmadı".into()
            } else {
                format!("{} yerel model önbelleği", roots.len())
            },
        }
    }

    fn allowlisted_roots(&self) -> Vec<PathBuf> {
        let mut out = Vec::new();
        if self.hf_hub_root.is_dir() {
            out.push(self.hf_hub_root.clone());
        }
        for r in &self.mlx_extra_roots {
            if r.is_dir() {
                out.push(r.clone());
            }
        }
        out
    }

    fn list_installed(&self) -> Vec<NormalizedModel> {
        let (graph, info_map) = self.scan_all();
        let mut out = Vec::new();
        for (id, (primary, symlink_target, meta)) in info_map {
            let (total, shared, net) = graph.size_breakdown(&id);
            let plan =
                graph.plan_delete("MLX / Hugging Face", &id, DeleteMode::CleanComplete, false);
            let mut files = Vec::new();
            for f in plan.files_to_remove {
                files.push(ModelFileEntry {
                    path: f.path,
                    size_bytes: f.size_bytes,
                    is_symlink: f.is_symlink,
                    symlink_target: f.symlink_target,
                    is_shared_blob: false,
                    shared_with: Vec::new(),
                });
            }
            for s in plan.shared_files_preserved {
                files.push(ModelFileEntry {
                    path: s.path,
                    size_bytes: s.size_bytes,
                    is_symlink: false,
                    symlink_target: None,
                    is_shared_blob: true,
                    shared_with: s.referenced_by,
                });
            }
            let primary_insp = inspect_path(&primary);
            out.push(NormalizedModel {
                id: id.clone(),
                name: id.clone(),
                provider: ProviderKind::MlxHuggingFace,
                provider_label: "MLX / Hugging Face".into(),
                state: ModelState::OnDisk,
                total_size_bytes: total,
                shared_size_bytes: shared,
                net_reclaimable_bytes: net,
                vram_bytes: None,
                quantization: meta.as_ref().and_then(|m| m.quantization.clone()),
                last_used_epoch: file_mtime_epoch(&primary),
                primary_path: Some(primary_insp.path),
                symlink_target: primary_insp.symlink_target.or(symlink_target),
                files,
                metadata: meta,
                can_unload: false,
                can_delete: true,
                read_only_endpoint: None,
            });
        }
        out.sort_by_key(|m| std::cmp::Reverse(m.total_size_bytes));
        out
    }

    fn list_loaded(&self) -> Vec<NormalizedModel> {
        Vec::new()
    }

    fn inspect_metadata(&self, model_id: &str) -> Option<ModelArchMetadata> {
        let (_, info_map) = self.scan_all();
        info_map.get(model_id).and_then(|(_, _, m)| m.clone())
    }

    fn unload(&self, _model_id: &str) -> Result<bool, String> {
        Err("Disk üzerindeki Hugging Face / MLX önbellek modelleri bellekten boşaltılmaz.".into())
    }

    fn plan_delete(&self, model_id: &str, mode: DeleteMode) -> Result<DeletePlan, String> {
        let (graph, info_map) = self.scan_all();
        if !info_map.contains_key(model_id) {
            return Err(format!("Hugging Face / MLX modeli bulunamadı: {model_id}"));
        }
        Ok(graph.plan_delete("MLX / Hugging Face", model_id, mode, false))
    }

    fn apply_delete(
        &self,
        model_id: &str,
        mode: DeleteMode,
        confirmed: bool,
        second_confirm: bool,
    ) -> Result<DeleteOutcome, String> {
        if !confirmed {
            return Err("Silme için açık kullanıcı onayı gereklidir.".into());
        }
        if mode == DeleteMode::CleanComplete && !second_confirm {
            return Err("Artıksız tam silme için ikinci onay zorunludur.".into());
        }
        let plan = self.plan_delete(model_id, mode)?;
        let guard = PathGuard::new(self.allowlisted_roots());
        let mut removed_paths = Vec::new();
        let mut trashed_paths = Vec::new();
        let mut freed = 0u64;

        for item in &plan.files_to_remove {
            let validated = guard
                .validate_target(Path::new(&item.path))
                .map_err(|e| format!("PathGuard reddetti ({}): {e}", item.path))?;
            if mode == DeleteMode::Safe && !validated.is_symlink {
                let _ = exis_macos::move_to_trash(&validated.path)?;
                trashed_paths.push(item.path.clone());
            } else {
                // Symlinks are always unlinked directly without following the target
                fs::remove_file(&validated.path)
                    .map_err(|e| format!("Dosya silinemedi ({}): {e}", item.path))?;
                removed_paths.push(item.path.clone());
            }
            freed = freed.saturating_add(item.size_bytes);
        }

        Ok(DeleteOutcome {
            model_id: model_id.to_string(),
            provider: ProviderKind::MlxHuggingFace,
            removed_paths,
            trashed_paths,
            preserved_shared_paths: plan
                .shared_files_preserved
                .into_iter()
                .map(|s| s.path)
                .collect(),
            freed_bytes: freed,
            used_provider_api: false,
        })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn hf_hub_separates_snapshot_symlinks_from_real_blobs() {
        let root = std::env::temp_dir().join(format!("exis-hf-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let repo = root.join("models--mlx-community--Qwen2.5-7B-Instruct-4bit");
        let snap = repo.join("snapshots/abc123");
        let blobs = repo.join("blobs");
        fs::create_dir_all(&snap).expect("mkdir snap");
        fs::create_dir_all(&blobs).expect("mkdir blobs");

        let cfg_blob = blobs.join("blob-cfg");
        let wt_blob = blobs.join("blob-wt");
        fs::write(
            &cfg_blob,
            r#"{"model_type":"qwen2","num_hidden_layers":28,"num_attention_heads":28,"num_key_value_heads":4,"hidden_size":3584,"quantization":{"bits":4,"group_size":64}}"#,
        )
        .expect("write cfg");
        fs::write(&wt_blob, vec![9u8; 8192]).expect("write wt");

        #[cfg(unix)]
        {
            std::os::unix::fs::symlink(&cfg_blob, snap.join("config.json")).expect("link cfg");
            std::os::unix::fs::symlink(&wt_blob, snap.join("model.safetensors")).expect("link wt");
        }

        let prov = HuggingFaceMlxProvider::with_roots(root.clone(), vec![]);
        let models = prov.list_installed();
        assert_eq!(models.len(), 1);
        assert_eq!(models[0].name, "mlx-community/Qwen2.5-7B-Instruct-4bit");
        assert_eq!(models[0].quantization.as_deref(), Some("4-bit (g64)"));
        assert!(models[0]
            .files
            .iter()
            .any(|f| f.is_symlink && f.symlink_target.is_some()));
        assert!(models[0].total_size_bytes >= 8192);

        let _ = fs::remove_dir_all(&root);
    }
}
