use crate::trait_def::ModelProvider;
use crate::types::{
    file_mtime_epoch, local_http_agent, read_bounded_body, DeleteOutcome, ModelArchMetadata,
    ModelFileEntry, ModelState, NormalizedModel, ProviderKind, ProviderStatus,
    MAX_LOCAL_HTTP_BODY_BYTES,
};
use exis_core::path_guard::PathGuard;
use exis_core::ref_count::{BlobRefGraph, DeleteMode, DeletePlan, ModelBlobRef};
use serde::Deserialize;
use std::collections::HashMap;
use std::fs;
use std::path::{Path, PathBuf};
use std::time::Duration;
use walkdir::WalkDir;

const OLLAMA_BASE_URL: &str = "http://127.0.0.1:11434";

#[derive(Deserialize, Default)]
struct OllamaTagsResp {
    #[serde(default)]
    models: Vec<OllamaTagItem>,
}

#[derive(Deserialize, Default)]
struct OllamaTagItem {
    #[serde(default)]
    name: String,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    details: OllamaTagDetails,
}

#[derive(Deserialize, Default)]
struct OllamaTagDetails {
    #[serde(default)]
    family: String,
    #[serde(default)]
    parameter_size: String,
    #[serde(default)]
    quantization_level: String,
    #[serde(default)]
    format: String,
}

#[derive(Deserialize, Default)]
struct OllamaPsResp {
    #[serde(default)]
    models: Vec<OllamaPsItem>,
}

#[derive(Deserialize, Default)]
struct OllamaPsItem {
    #[serde(default)]
    name: String,
    #[serde(default)]
    size: u64,
    #[serde(default)]
    size_vram: u64,
}

#[derive(Deserialize, Default)]
struct OllamaManifest {
    #[serde(default)]
    config: Option<OllamaManifestLayer>,
    #[serde(default)]
    layers: Vec<OllamaManifestLayer>,
}

#[derive(Deserialize, Default)]
struct OllamaManifestLayer {
    #[serde(default)]
    digest: String,
    #[serde(default)]
    size: u64,
}

#[derive(Clone, Debug)]
pub struct OllamaProvider {
    models_root: PathBuf,
    api_base: String,
}

impl OllamaProvider {
    pub fn default_local() -> Self {
        let root = std::env::var_os("OLLAMA_MODELS")
            .filter(|v| !v.is_empty())
            .map(PathBuf::from)
            .unwrap_or_else(|| {
                let home = std::env::var_os("HOME")
                    .map(PathBuf::from)
                    .unwrap_or_else(|| PathBuf::from("."));
                home.join(".ollama").join("models")
            });
        Self {
            models_root: root,
            api_base: OLLAMA_BASE_URL.into(),
        }
    }

    pub fn with_root(models_root: PathBuf, api_base: Option<String>) -> Self {
        Self {
            models_root,
            api_base: api_base.unwrap_or_else(|| OLLAMA_BASE_URL.into()),
        }
    }

    fn fetch_tags(&self) -> Option<Vec<OllamaTagItem>> {
        let url = format!("{}/api/tags", self.api_base);
        let resp = local_http_agent(Duration::from_millis(250))
            .get(&url)
            .call()
            .ok()?;
        let body = read_bounded_body(resp, MAX_LOCAL_HTTP_BODY_BYTES).ok()?;
        let parsed: OllamaTagsResp = serde_json::from_str(&body).ok()?;
        Some(parsed.models)
    }

    fn fetch_ps(&self) -> Option<Vec<OllamaPsItem>> {
        let url = format!("{}/api/ps", self.api_base);
        let resp = local_http_agent(Duration::from_millis(250))
            .get(&url)
            .call()
            .ok()?;
        let body = read_bounded_body(resp, MAX_LOCAL_HTTP_BODY_BYTES).ok()?;
        let parsed: OllamaPsResp = serde_json::from_str(&body).ok()?;
        Some(parsed.models)
    }

    /// Scans `~/.ollama/models/manifests` and links every manifest to its `blobs/sha256-*`
    /// files in a `BlobRefGraph` so shared layers across models are accurately reference-counted.
    pub fn scan_disk_blob_graph(&self) -> (BlobRefGraph, HashMap<String, PathBuf>) {
        let mut graph = BlobRefGraph::new();
        let mut manifest_paths = HashMap::new();
        let manifests_dir = self.models_root.join("manifests");
        let blobs_dir = self.models_root.join("blobs");
        if !manifests_dir.is_dir() {
            return (graph, manifest_paths);
        }

        for entry in WalkDir::new(&manifests_dir)
            .max_depth(6)
            .follow_links(false)
            .into_iter()
            .flatten()
        {
            if !entry.file_type().is_file() {
                continue;
            }
            let manifest_path = entry.path().to_path_buf();
            let Ok(rel) = manifest_path.strip_prefix(&manifests_dir) else {
                continue;
            };
            let parts: Vec<String> = rel
                .components()
                .map(|c| c.as_os_str().to_string_lossy().to_string())
                .collect();
            if parts.len() < 3 {
                continue;
            }
            // Typical layout: registry.ollama.ai / library / llama3.2 / latest -> "llama3.2:latest"
            let model_name = if parts.len() == 4 && parts[1] == "library" {
                format!("{}:{}", parts[2], parts[3])
            } else if parts.len() >= 4 {
                format!("{}/{}:{}", parts[1], parts[2], parts[3])
            } else {
                format!("{}:{}", parts[parts.len() - 2], parts[parts.len() - 1])
            };

            let Ok(raw) = fs::read_to_string(&manifest_path) else {
                continue;
            };
            let Ok(parsed) = serde_json::from_str::<OllamaManifest>(&raw) else {
                continue;
            };

            let manifest_size = fs::metadata(&manifest_path).map(|m| m.len()).unwrap_or(0);
            let mut refs = vec![ModelBlobRef {
                path: manifest_path.clone(),
                size_bytes: manifest_size,
                is_shared_blob: false,
                is_symlink: false,
                symlink_target: None,
            }];

            let mut digests = Vec::new();
            if let Some(cfg) = parsed.config {
                if !cfg.digest.is_empty() {
                    digests.push((cfg.digest, cfg.size));
                }
            }
            for layer in parsed.layers {
                if !layer.digest.is_empty() {
                    digests.push((layer.digest, layer.size));
                }
            }

            for (digest, declared_size) in digests {
                let blob_name = digest.replace(':', "-");
                if blob_name.contains('/') || blob_name.contains("..") {
                    continue;
                }
                let blob_path = blobs_dir.join(blob_name);
                let size = fs::metadata(&blob_path)
                    .map(|m| m.len())
                    .unwrap_or(declared_size);
                refs.push(ModelBlobRef {
                    path: blob_path,
                    size_bytes: size,
                    is_shared_blob: true,
                    is_symlink: false,
                    symlink_target: None,
                });
            }

            manifest_paths.insert(model_name.clone(), manifest_path);
            graph.register_model(model_name, refs);
        }

        (graph, manifest_paths)
    }

    fn delete_via_api(&self, model_id: &str) -> Result<(), String> {
        let url = format!("{}/api/delete", self.api_base);
        let payload = serde_json::json!({ "name": model_id }).to_string();
        let resp = local_http_agent(Duration::from_secs(10))
            .delete(&url)
            .header("Content-Type", "application/json")
            .force_send_body()
            .send(payload.as_str())
            .map_err(|e| format!("Ollama /api/delete başarısız: {e}"))?;
        if resp.status().is_success() {
            Ok(())
        } else {
            Err(format!(
                "Ollama /api/delete hata kodu döndürdü: {}",
                resp.status()
            ))
        }
    }
}

impl ModelProvider for OllamaProvider {
    fn kind(&self) -> ProviderKind {
        ProviderKind::Ollama
    }

    fn detect(&self) -> ProviderStatus {
        let api_ok = self.fetch_tags().is_some();
        let disk_ok = self.models_root.is_dir();
        ProviderStatus {
            provider: ProviderKind::Ollama,
            label: "Ollama".into(),
            detected: api_ok || disk_ok,
            api_reachable: api_ok,
            root_paths: if disk_ok {
                vec![self.models_root.to_string_lossy().to_string()]
            } else {
                Vec::new()
            },
            detail: match (api_ok, disk_ok) {
                (true, true) => "API (127.0.0.1:11434) + yerel depo".into(),
                (true, false) => "API (127.0.0.1:11434)".into(),
                (false, true) => "Disk deposu (servis kapalı)".into(),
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
        let (graph, manifest_paths) = self.scan_disk_blob_graph();
        let loaded_map: HashMap<String, OllamaPsItem> = self
            .fetch_ps()
            .unwrap_or_default()
            .into_iter()
            .map(|m| (m.name.clone(), m))
            .collect();
        let api_tags: HashMap<String, OllamaTagItem> = self
            .fetch_tags()
            .unwrap_or_default()
            .into_iter()
            .map(|m| (m.name.clone(), m))
            .collect();

        let mut all_names: std::collections::BTreeSet<String> =
            manifest_paths.keys().cloned().collect();
        all_names.extend(api_tags.keys().cloned());

        let mut out = Vec::new();
        for name in all_names {
            let (disk_total, disk_shared, disk_net) = graph.size_breakdown(&name);
            let api_item = api_tags.get(&name);
            let loaded = loaded_map.get(&name);
            let total_size_bytes = if disk_total > 0 {
                disk_total
            } else {
                api_item.map_or(0, |t| t.size)
            };
            let net_reclaimable_bytes = if disk_total > 0 {
                disk_net
            } else {
                total_size_bytes
            };
            let primary_path = manifest_paths.get(&name).cloned();
            let last_used_epoch = primary_path.as_deref().and_then(file_mtime_epoch);

            let plan = graph.plan_delete("Ollama", &name, DeleteMode::CleanComplete, false);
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

            let quant = api_item
                .map(|t| t.details.quantization_level.clone())
                .filter(|s| !s.is_empty());
            let metadata = api_item.map(|t| ModelArchMetadata {
                format: if t.details.format.is_empty() {
                    "gguf".into()
                } else {
                    t.details.format.clone()
                },
                family: (!t.details.family.is_empty()).then(|| t.details.family.clone()),
                parameter_size: (!t.details.parameter_size.is_empty())
                    .then(|| t.details.parameter_size.clone()),
                quantization: quant.clone(),
                context_length: None,
                num_layers: None,
                num_kv_heads: None,
                head_dim: None,
            });

            out.push(NormalizedModel {
                id: name.clone(),
                name: name.clone(),
                provider: ProviderKind::Ollama,
                provider_label: "Ollama".into(),
                state: if loaded.is_some() {
                    ModelState::Loaded
                } else {
                    ModelState::OnDisk
                },
                total_size_bytes,
                shared_size_bytes: disk_shared,
                net_reclaimable_bytes,
                vram_bytes: loaded.map(|l| if l.size_vram > 0 { l.size_vram } else { l.size }),
                quantization: quant,
                last_used_epoch,
                primary_path: primary_path.map(|p| p.to_string_lossy().to_string()),
                symlink_target: None,
                files,
                metadata,
                can_unload: loaded.is_some(),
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
        let url = format!("{}/api/show", self.api_base);
        let payload = serde_json::json!({ "name": model_id }).to_string();
        let resp = local_http_agent(Duration::from_secs(2))
            .post(&url)
            .header("Content-Type", "application/json")
            .send(payload.as_str())
            .ok()?;
        let body = read_bounded_body(resp, MAX_LOCAL_HTTP_BODY_BYTES).ok()?;
        let val: serde_json::Value = serde_json::from_str(&body).ok()?;
        let details = val.get("details");
        let info = val.get("model_info").and_then(|v| v.as_object());

        let find_u32_suffix = |suffix: &str| -> Option<u32> {
            let map = info?;
            for (k, v) in map {
                if k.ends_with(suffix) {
                    if let Some(n) = v.as_u64().and_then(|n| u32::try_from(n).ok()) {
                        return Some(n);
                    }
                }
            }
            None
        };

        let layers = find_u32_suffix(".block_count");
        let kv_heads = find_u32_suffix(".attention.head_count_kv");
        let attn_heads = find_u32_suffix(".attention.head_count");
        let embd = find_u32_suffix(".embedding_length");
        let key_len = find_u32_suffix(".attention.key_length");
        let ctx = find_u32_suffix(".context_length");

        let head_dim = key_len.or_else(|| match (embd, attn_heads) {
            (Some(e), Some(h)) if h > 0 => Some(e / h),
            _ => None,
        });

        Some(ModelArchMetadata {
            format: details
                .and_then(|d| d.get("format"))
                .and_then(|v| v.as_str())
                .unwrap_or("gguf")
                .to_string(),
            family: details
                .and_then(|d| d.get("family"))
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .map(str::to_string),
            parameter_size: details
                .and_then(|d| d.get("parameter_size"))
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .map(str::to_string),
            quantization: details
                .and_then(|d| d.get("quantization_level"))
                .and_then(|v| v.as_str())
                .filter(|s| !s.is_empty())
                .map(str::to_string),
            context_length: ctx,
            num_layers: layers,
            num_kv_heads: kv_heads.or(attn_heads),
            head_dim,
        })
    }

    fn unload(&self, model_id: &str) -> Result<bool, String> {
        let url = format!("{}/api/generate", self.api_base);
        let payload = serde_json::json!({ "model": model_id, "keep_alive": 0 }).to_string();
        let resp = local_http_agent(Duration::from_secs(3))
            .post(&url)
            .header("Content-Type", "application/json")
            .send(payload.as_str())
            .map_err(|e| format!("Ollama model boşaltılamadı: {e}"))?;
        Ok(resp.status().is_success())
    }

    fn plan_delete(&self, model_id: &str, mode: DeleteMode) -> Result<DeletePlan, String> {
        let (graph, manifests) = self.scan_disk_blob_graph();
        let api_reachable = self.fetch_tags().is_some();
        let exists_on_disk = manifests.contains_key(model_id);
        if !exists_on_disk && !api_reachable {
            return Err(format!("Ollama modeli bulunamadı: {model_id}"));
        }
        let uses_api = mode == DeleteMode::Safe && api_reachable;
        Ok(graph.plan_delete("Ollama", model_id, mode, uses_api))
    }

    fn apply_delete(
        &self,
        model_id: &str,
        mode: DeleteMode,
        confirmed: bool,
        second_confirm: bool,
    ) -> Result<DeleteOutcome, String> {
        if !confirmed {
            return Err("Model silme için açık kullanıcı onayı gereklidir.".into());
        }
        if mode == DeleteMode::CleanComplete && !second_confirm {
            return Err("Artıksız tam silme için ikinci doğrulama onayı zorunludur.".into());
        }

        let plan = self.plan_delete(model_id, mode)?;
        let preserved: Vec<String> = plan
            .shared_files_preserved
            .iter()
            .map(|s| s.path.clone())
            .collect();

        if plan.uses_provider_api {
            self.delete_via_api(model_id)?;
            return Ok(DeleteOutcome {
                model_id: model_id.to_string(),
                provider: ProviderKind::Ollama,
                removed_paths: plan.files_to_remove.into_iter().map(|f| f.path).collect(),
                trashed_paths: Vec::new(),
                preserved_shared_paths: preserved,
                freed_bytes: plan.net_reclaimable_bytes,
                used_provider_api: true,
            });
        }

        // Fallback or CleanComplete: strictly validate every single file via PathGuard
        // and NEVER touch shared blobs (`ref_count > 1`).
        let guard = PathGuard::new(self.allowlisted_roots());
        let mut removed_paths = Vec::new();
        let mut trashed_paths = Vec::new();
        let mut freed = 0u64;

        for item in &plan.files_to_remove {
            let p = Path::new(&item.path);
            let validated = guard
                .validate_target(p)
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
            provider: ProviderKind::Ollama,
            removed_paths,
            trashed_paths,
            preserved_shared_paths: preserved,
            freed_bytes: freed,
            used_provider_api: false,
        })
    }

    fn bench_endpoint(&self, _model_id: &str) -> Option<String> {
        Some(format!("{}/api/generate", self.api_base))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ollama_disk_manifest_ref_count_protects_shared_blob_on_clean_delete() {
        let root =
            std::env::temp_dir().join(format!("exis-ollama-provider-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&root);
        let man_dir = root.join("manifests/registry.ollama.ai/library");
        let blobs_dir = root.join("blobs");
        fs::create_dir_all(man_dir.join("llama3")).expect("mkdir llama3");
        fs::create_dir_all(man_dir.join("llama3-custom")).expect("mkdir custom");
        fs::create_dir_all(&blobs_dir).expect("mkdir blobs");

        let shared_blob = blobs_dir.join("sha256-aaaa");
        let only_custom_blob = blobs_dir.join("sha256-bbbb");
        fs::write(&shared_blob, vec![1u8; 4096]).expect("write shared");
        fs::write(&only_custom_blob, vec![2u8; 1024]).expect("write unique");

        let m1 = r#"{"layers":[{"digest":"sha256:aaaa","size":4096}]}"#;
        let m2 = r#"{"layers":[{"digest":"sha256:aaaa","size":4096},{"digest":"sha256:bbbb","size":1024}]}"#;
        let p1 = man_dir.join("llama3/latest");
        let p2 = man_dir.join("llama3-custom/latest");
        fs::write(&p1, m1).expect("write m1");
        fs::write(&p2, m2).expect("write m2");

        // Point API to an unreachable closed port so test exercises purely local disk logic
        let prov = OllamaProvider::with_root(root.clone(), Some("http://127.0.0.1:1".into()));
        let plan = prov
            .plan_delete("llama3-custom:latest", DeleteMode::CleanComplete)
            .expect("plan");
        assert_eq!(plan.shared_files_preserved.len(), 1);
        assert_eq!(
            plan.shared_files_preserved[0].referenced_by,
            vec!["llama3:latest".to_string()]
        );

        // Must reject without double confirm
        assert!(prov
            .apply_delete(
                "llama3-custom:latest",
                DeleteMode::CleanComplete,
                true,
                false
            )
            .is_err());

        // Double confirmed clean delete removes manifest + unique blob, preserves shared blob
        let res = prov
            .apply_delete(
                "llama3-custom:latest",
                DeleteMode::CleanComplete,
                true,
                true,
            )
            .expect("apply clean delete");
        assert!(!p2.exists(), "deleted model manifest should be gone");
        assert!(!only_custom_blob.exists(), "unique blob should be removed");
        assert!(
            shared_blob.exists(),
            "shared blob referenced by llama3:latest MUST survive!"
        );
        assert!(p1.exists(), "other model manifest MUST survive!");
        assert_eq!(res.preserved_shared_paths.len(), 1);

        let _ = fs::remove_dir_all(&root);
    }
}
