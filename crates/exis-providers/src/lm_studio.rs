use crate::gguf::{inspect_gguf_file, inspect_hf_config_json, is_valid_safetensors_file};
use crate::trait_def::ModelProvider;
use crate::types::{
    file_mtime_epoch, local_http_agent, read_bounded_body, DeleteOutcome, ModelArchMetadata,
    ModelFileEntry, ModelState, NormalizedModel, ProviderKind, ProviderStatus,
    MAX_LOCAL_HTTP_BODY_BYTES,
};
use exis_core::path_guard::PathGuard;
use exis_core::ref_count::{BlobRefGraph, DeleteMode, DeletePlan, ModelBlobRef};
use serde::Deserialize;
use std::collections::{BTreeSet, HashMap};
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;
use walkdir::WalkDir;

const LM_STUDIO_BASE_URL: &str = "http://127.0.0.1:1234";

#[derive(Deserialize, Default)]
struct OpenAiListResp {
    #[serde(default)]
    data: Vec<OpenAiModelItem>,
}

#[derive(Deserialize, Default)]
struct OpenAiModelItem {
    #[serde(default)]
    id: String,
}

#[derive(Clone, Debug)]
pub struct LmStudioProvider {
    models_root: PathBuf,
    api_base: String,
}

impl LmStudioProvider {
    pub fn default_local() -> Self {
        let home = std::env::var_os("HOME")
            .map(PathBuf::from)
            .unwrap_or_else(|| PathBuf::from("."));
        let primary = home.join(".lmstudio").join("models");
        let legacy = home.join(".cache").join("lm-studio").join("models");
        let root = if primary.is_dir() || !legacy.is_dir() {
            primary
        } else {
            legacy
        };
        Self {
            models_root: root,
            api_base: LM_STUDIO_BASE_URL.into(),
        }
    }

    pub fn with_root(models_root: PathBuf, api_base: Option<String>) -> Self {
        Self {
            models_root,
            api_base: api_base.unwrap_or_else(|| LM_STUDIO_BASE_URL.into()),
        }
    }

    fn fetch_loaded_ids(&self) -> Option<Vec<String>> {
        let url = format!("{}/v1/models", self.api_base);
        let resp = local_http_agent(Duration::from_millis(200))
            .get(&url)
            .call()
            .ok()?;
        let body = read_bounded_body(resp, MAX_LOCAL_HTTP_BODY_BYTES).ok()?;
        let parsed: OpenAiListResp = serde_json::from_str(&body).ok()?;
        Some(parsed.data.into_iter().map(|m| m.id).collect())
    }

    fn scan_disk_models(
        &self,
    ) -> (
        BlobRefGraph,
        HashMap<String, (PathBuf, Option<ModelArchMetadata>)>,
    ) {
        let mut graph = BlobRefGraph::new();
        let mut meta_map = HashMap::new();
        if !self.models_root.is_dir() {
            return (graph, meta_map);
        }

        let mut mlx_dirs: BTreeSet<PathBuf> = BTreeSet::new();

        for entry in WalkDir::new(&self.models_root)
            .max_depth(6)
            .follow_links(false)
            .into_iter()
            .flatten()
        {
            if !entry.file_type().is_file() {
                continue;
            }
            let p = entry.path();
            let fname = p.file_name().and_then(|n| n.to_str()).unwrap_or("");
            if fname == "config.json" {
                if let Some(parent) = p.parent() {
                    if inspect_hf_config_json(p).is_some() {
                        mlx_dirs.insert(parent.to_path_buf());
                    }
                }
                continue;
            }
            if p.extension()
                .and_then(|e| e.to_str())
                .is_some_and(|e| e.eq_ignore_ascii_case("gguf"))
            {
                // Verify real GGUF magic bytes — never trust extension blindly!
                let Some(meta) = inspect_gguf_file(p) else {
                    continue;
                };
                let rel = p
                    .strip_prefix(&self.models_root)
                    .unwrap_or(p)
                    .to_string_lossy()
                    .to_string();
                let size = fs::metadata(p).map(|m| m.len()).unwrap_or(0);
                graph.register_model(
                    rel.clone(),
                    vec![ModelBlobRef {
                        path: p.to_path_buf(),
                        size_bytes: size,
                        is_shared_blob: false,
                        is_symlink: false,
                        symlink_target: None,
                    }],
                );
                meta_map.insert(rel, (p.to_path_buf(), Some(meta)));
            }
        }

        for dir in mlx_dirs {
            let mut has_valid_weights = false;
            let mut refs = Vec::new();
            for entry in WalkDir::new(&dir)
                .max_depth(2)
                .follow_links(false)
                .into_iter()
                .flatten()
            {
                if !entry.file_type().is_file() {
                    continue;
                }
                let p = entry.path();
                if p.extension()
                    .and_then(|e| e.to_str())
                    .is_some_and(|e| e.eq_ignore_ascii_case("safetensors"))
                    && is_valid_safetensors_file(p)
                {
                    has_valid_weights = true;
                }
                let size = fs::metadata(p).map(|m| m.len()).unwrap_or(0);
                refs.push(ModelBlobRef {
                    path: p.to_path_buf(),
                    size_bytes: size,
                    is_shared_blob: false,
                    is_symlink: false,
                    symlink_target: None,
                });
            }
            if !has_valid_weights {
                continue;
            }
            let rel = dir
                .strip_prefix(&self.models_root)
                .unwrap_or(&dir)
                .to_string_lossy()
                .to_string();
            let meta = inspect_hf_config_json(&dir.join("config.json"));
            graph.register_model(rel.clone(), refs);
            meta_map.insert(rel, (dir, meta));
        }

        (graph, meta_map)
    }
}

impl ModelProvider for LmStudioProvider {
    fn kind(&self) -> ProviderKind {
        ProviderKind::LmStudio
    }

    fn detect(&self) -> ProviderStatus {
        let api_ok = self.fetch_loaded_ids().is_some();
        let disk_ok = self.models_root.is_dir();
        ProviderStatus {
            provider: ProviderKind::LmStudio,
            label: "LM Studio".into(),
            detected: api_ok || disk_ok,
            api_reachable: api_ok,
            root_paths: if disk_ok {
                vec![self.models_root.to_string_lossy().to_string()]
            } else {
                Vec::new()
            },
            detail: match (api_ok, disk_ok) {
                (true, true) => "API (127.0.0.1:1234) + yerel depo".into(),
                (true, false) => "API (127.0.0.1:1234)".into(),
                (false, true) => "Disk deposu (~/.lmstudio/models)".into(),
                (false, false) => "Algılanmadı".into(),
            },
        }
    }

    fn allowlisted_roots(&self) -> Vec<PathBuf> {
        if self.models_root.is_dir() {
            vec![self.models_root.clone()]
        } else {
            Vec::new()
        }
    }

    fn list_installed(&self) -> Vec<NormalizedModel> {
        let (graph, meta_map) = self.scan_disk_models();
        let loaded_ids: Vec<String> = self.fetch_loaded_ids().unwrap_or_default();
        let mut out = Vec::new();

        for (id, (primary, meta)) in meta_map {
            let (total, shared, net) = graph.size_breakdown(&id);
            let id_lower = id.to_ascii_lowercase();
            let is_loaded = loaded_ids.iter().any(|l| {
                let ll = l.to_ascii_lowercase();
                id_lower.contains(&ll) || ll.contains(&id_lower)
            });
            let plan = graph.plan_delete("LM Studio", &id, DeleteMode::Safe, false);
            let files = plan
                .files_to_remove
                .into_iter()
                .map(|f| ModelFileEntry {
                    path: f.path,
                    size_bytes: f.size_bytes,
                    is_symlink: f.is_symlink,
                    symlink_target: f.symlink_target,
                    is_shared_blob: false,
                    shared_with: Vec::new(),
                })
                .collect();

            out.push(NormalizedModel {
                id: id.clone(),
                name: id.clone(),
                provider: ProviderKind::LmStudio,
                provider_label: "LM Studio".into(),
                state: if is_loaded {
                    ModelState::Loaded
                } else {
                    ModelState::OnDisk
                },
                total_size_bytes: total,
                shared_size_bytes: shared,
                net_reclaimable_bytes: net,
                vram_bytes: None,
                quantization: meta.as_ref().and_then(|m| m.quantization.clone()),
                last_used_epoch: file_mtime_epoch(&primary),
                primary_path: Some(primary.to_string_lossy().to_string()),
                symlink_target: None,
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
        self.list_installed()
            .into_iter()
            .filter(|m| m.state == ModelState::Loaded)
            .collect()
    }

    fn inspect_metadata(&self, model_id: &str) -> Option<ModelArchMetadata> {
        let (_, meta_map) = self.scan_disk_models();
        meta_map.get(model_id).and_then(|(_, m)| m.clone())
    }

    fn unload(&self, _model_id: &str) -> Result<bool, String> {
        Err(
            "LM Studio HTTP API tekil model boşaltmayı desteklemiyor; LM Studio içinden boşaltın."
                .into(),
        )
    }

    fn plan_delete(&self, model_id: &str, mode: DeleteMode) -> Result<DeletePlan, String> {
        let (graph, meta_map) = self.scan_disk_models();
        if !meta_map.contains_key(model_id) {
            return Err(format!("LM Studio modeli bulunamadı: {model_id}"));
        }
        Ok(graph.plan_delete("LM Studio", model_id, mode, false))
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
            if mode == DeleteMode::Safe {
                let _ = exis_macos::move_to_trash(&validated.path)?;
                trashed_paths.push(item.path.clone());
            } else {
                fs::remove_file(&validated.path)
                    .map_err(|e| format!("Dosya silinemedi ({}): {e}", item.path))?;
                removed_paths.push(item.path.clone());
            }
            freed = freed.saturating_add(item.size_bytes);
        }

        Ok(DeleteOutcome {
            model_id: model_id.to_string(),
            provider: ProviderKind::LmStudio,
            removed_paths,
            trashed_paths,
            preserved_shared_paths: Vec::new(),
            freed_bytes: freed,
            used_provider_api: false,
        })
    }

    fn bench_endpoint(&self, _model_id: &str) -> Option<String> {
        Some(format!("{}/v1/chat/completions", self.api_base))
    }
}
