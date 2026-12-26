use crate::trait_def::ModelProvider;
use crate::types::{
    is_strictly_loopback_url, local_http_agent, read_bounded_body, DeleteOutcome,
    ModelArchMetadata, ModelState, NormalizedModel, ProviderKind, ProviderStatus,
    MAX_LOCAL_HTTP_BODY_BYTES,
};
use exis_core::ref_count::{DeleteMode, DeletePlan};
use serde::Deserialize;
use std::path::PathBuf;
use std::time::Duration;

#[derive(Deserialize, Default)]
struct OpenAiModelsResp {
    #[serde(default)]
    data: Vec<OpenAiModelEntry>,
}

#[derive(Deserialize, Default)]
struct OpenAiModelEntry {
    #[serde(default)]
    id: String,
}

/// Strictly loopback (`127.0.0.1` / `localhost`) read-only inventory & benchmark provider
/// for local OpenAI-compatible inference servers (llama.cpp `:8080`, mlx_lm `:8000`, KoboldCpp `:5001`).
#[derive(Clone, Debug)]
pub struct LocalOpenAiProvider {
    endpoints: Vec<(String, String)>,
}

impl LocalOpenAiProvider {
    pub fn default_local() -> Self {
        Self::new(vec![
            ("llama.cpp".into(), "http://127.0.0.1:8080".into()),
            ("Apple MLX Server".into(), "http://127.0.0.1:8000".into()),
            ("KoboldCpp".into(), "http://127.0.0.1:5001".into()),
        ])
    }

    pub fn new(candidates: Vec<(String, String)>) -> Self {
        // Enforce 100% offline/loopback privacy boundary at construction
        let endpoints = candidates
            .into_iter()
            .filter(|(_, url)| is_strictly_loopback_url(url))
            .collect();
        Self { endpoints }
    }

    fn probe_endpoint(&self, base_url: &str) -> Option<Vec<String>> {
        if !is_strictly_loopback_url(base_url) {
            return None;
        }
        let url = format!("{}/v1/models", base_url.trim_end_matches('/'));
        let resp = local_http_agent(Duration::from_millis(180))
            .get(&url)
            .call()
            .ok()?;
        let body = read_bounded_body(resp, MAX_LOCAL_HTTP_BODY_BYTES).ok()?;
        let parsed: OpenAiModelsResp = serde_json::from_str(&body).ok()?;
        Some(
            parsed
                .data
                .into_iter()
                .map(|m| m.id)
                .filter(|id| !id.trim().is_empty())
                .collect(),
        )
    }
}

impl ModelProvider for LocalOpenAiProvider {
    fn kind(&self) -> ProviderKind {
        ProviderKind::OpenAiCompatible
    }

    fn detect(&self) -> ProviderStatus {
        let mut active = Vec::new();
        for (label, url) in &self.endpoints {
            if self.probe_endpoint(url).is_some() {
                active.push(format!("{label} ({url})"));
            }
        }
        ProviderStatus {
            provider: ProviderKind::OpenAiCompatible,
            label: "Local OpenAI API (127.0.0.1)".into(),
            detected: !active.is_empty(),
            api_reachable: !active.is_empty(),
            root_paths: Vec::new(),
            detail: if active.is_empty() {
                "Açık yerel OpenAI uç noktası yok".into()
            } else {
                active.join(", ")
            },
        }
    }

    fn allowlisted_roots(&self) -> Vec<PathBuf> {
        Vec::new()
    }

    fn list_installed(&self) -> Vec<NormalizedModel> {
        let mut out = Vec::new();
        for (label, base_url) in &self.endpoints {
            let Some(models) = self.probe_endpoint(base_url) else {
                continue;
            };
            for mid in models {
                out.push(NormalizedModel {
                    id: format!("{base_url}::{mid}"),
                    name: mid,
                    provider: ProviderKind::OpenAiCompatible,
                    provider_label: label.clone(),
                    state: ModelState::Loaded,
                    total_size_bytes: 0,
                    shared_size_bytes: 0,
                    net_reclaimable_bytes: 0,
                    vram_bytes: None,
                    quantization: None,
                    last_used_epoch: None,
                    primary_path: None,
                    symlink_target: None,
                    files: Vec::new(),
                    metadata: None,
                    can_unload: false,
                    can_delete: false,
                    read_only_endpoint: Some(base_url.clone()),
                });
            }
        }
        out
    }

    fn list_loaded(&self) -> Vec<NormalizedModel> {
        self.list_installed()
    }

    fn inspect_metadata(&self, _model_id: &str) -> Option<ModelArchMetadata> {
        None
    }

    fn unload(&self, _model_id: &str) -> Result<bool, String> {
        Err("Yerel OpenAI-uyumlu uç noktalar salt-okunur envanter ve benchmark modundadır.".into())
    }

    fn plan_delete(&self, _model_id: &str, _mode: DeleteMode) -> Result<DeletePlan, String> {
        Err("Yerel OpenAI-uyumlu uç noktalardan dosya silme salt-okunur olarak kapalıdır.".into())
    }

    fn apply_delete(
        &self,
        _model_id: &str,
        _mode: DeleteMode,
        _confirmed: bool,
        _second_confirm: bool,
    ) -> Result<DeleteOutcome, String> {
        Err("Yerel OpenAI-uyumlu uç noktalardan dosya silme desteklenmez.".into())
    }

    fn bench_endpoint(&self, model_id: &str) -> Option<String> {
        let base = model_id.split("::").next()?;
        if is_strictly_loopback_url(base) {
            Some(format!(
                "{}/v1/chat/completions",
                base.trim_end_matches('/')
            ))
        } else {
            None
        }
    }
}
