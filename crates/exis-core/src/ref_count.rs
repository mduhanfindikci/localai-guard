use serde::{Deserialize, Serialize};
use std::collections::{BTreeMap, BTreeSet};
use std::path::PathBuf;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum DeleteMode {
    /// Default safe mode: Ollama `/api/delete` or move model files to macOS Trash.
    Safe,
    /// Double-confirmed clean deletion: removes model-exclusive manifests/weights/locks/snapshots
    /// while strictly preserving any shared blob with `ref_count > 1`.
    CleanComplete,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelBlobRef {
    pub path: PathBuf,
    pub size_bytes: u64,
    pub is_shared_blob: bool,
    pub is_symlink: bool,
    pub symlink_target: Option<PathBuf>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PlannedRemovalItem {
    pub path: String,
    pub size_bytes: u64,
    pub is_symlink: bool,
    pub symlink_target: Option<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct PreservedSharedItem {
    pub path: String,
    pub size_bytes: u64,
    pub referenced_by: Vec<String>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct DeletePlan {
    pub model_id: String,
    pub provider: String,
    pub mode: DeleteMode,
    pub files_to_remove: Vec<PlannedRemovalItem>,
    pub shared_files_preserved: Vec<PreservedSharedItem>,
    pub total_model_bytes: u64,
    pub shared_bytes_preserved: u64,
    pub net_reclaimable_bytes: u64,
    pub requires_double_confirm: bool,
    pub uses_provider_api: bool,
}

/// Shared-blob reference counter across all installed models of a provider.
/// Guarantees that deleting model A NEVER corrupts or removes blobs referenced by model B.
#[derive(Clone, Debug, Default)]
pub struct BlobRefGraph {
    model_files: BTreeMap<String, Vec<ModelBlobRef>>,
    blob_owners: BTreeMap<PathBuf, BTreeSet<String>>,
}

impl BlobRefGraph {
    pub fn new() -> Self {
        Self::default()
    }

    pub fn register_model(&mut self, model_id: impl Into<String>, files: Vec<ModelBlobRef>) {
        let id = model_id.into();
        for f in &files {
            let key = if f.is_symlink {
                f.symlink_target.clone().unwrap_or_else(|| f.path.clone())
            } else {
                f.path.clone()
            };
            if f.is_shared_blob {
                self.blob_owners.entry(key).or_default().insert(id.clone());
            }
        }
        self.model_files.insert(id, files);
    }

    pub fn ref_count(&self, blob_path: &PathBuf) -> usize {
        self.blob_owners.get(blob_path).map_or(0, BTreeSet::len)
    }

    pub fn other_owners(&self, blob_path: &PathBuf, excluding_model: &str) -> Vec<String> {
        self.blob_owners
            .get(blob_path)
            .map(|set| {
                set.iter()
                    .filter(|m| m.as_str() != excluding_model)
                    .cloned()
                    .collect()
            })
            .unwrap_or_default()
    }

    /// Computes exact total, shared, and net reclaimable disk bytes for a given model.
    pub fn size_breakdown(&self, model_id: &str) -> (u64, u64, u64) {
        let Some(files) = self.model_files.get(model_id) else {
            return (0, 0, 0);
        };
        let mut seen_real = BTreeSet::new();
        let mut total = 0u64;
        let mut shared = 0u64;
        let mut net = 0u64;
        for f in files {
            let canonical_key = if f.is_symlink {
                f.symlink_target.clone().unwrap_or_else(|| f.path.clone())
            } else {
                f.path.clone()
            };
            // Avoid double-counting a symlink + its target blob if both are registered
            if !seen_real.insert(canonical_key.clone()) {
                continue;
            }
            total = total.saturating_add(f.size_bytes);
            if f.is_shared_blob && !self.other_owners(&canonical_key, model_id).is_empty() {
                shared = shared.saturating_add(f.size_bytes);
            } else {
                net = net.saturating_add(f.size_bytes);
            }
        }
        (total, shared, net)
    }

    /// Builds a transparent, verifiable deletion plan showing exact files to remove,
    /// shared blobs preserved (with which other models depend on them), and net reclaimable space.
    pub fn plan_delete(
        &self,
        provider: impl Into<String>,
        model_id: &str,
        mode: DeleteMode,
        uses_provider_api: bool,
    ) -> DeletePlan {
        let mut files_to_remove = Vec::new();
        let mut shared_files_preserved = Vec::new();
        let mut seen_remove = BTreeSet::new();
        let mut seen_preserved = BTreeSet::new();
        let mut total_model_bytes = 0u64;
        let mut shared_bytes_preserved = 0u64;
        let mut net_reclaimable_bytes = 0u64;

        if let Some(files) = self.model_files.get(model_id) {
            for f in files {
                if f.is_symlink {
                    // Symlink itself (e.g., HF snapshot entry) belongs strictly to this model;
                    // removing the symlink frees 0 blob bytes directly — blob accounting happens on target.
                    if seen_remove.insert(f.path.clone()) {
                        files_to_remove.push(PlannedRemovalItem {
                            path: f.path.to_string_lossy().to_string(),
                            size_bytes: 0,
                            is_symlink: true,
                            symlink_target: f
                                .symlink_target
                                .as_ref()
                                .map(|t| t.to_string_lossy().to_string()),
                        });
                    }
                    continue;
                }

                total_model_bytes = total_model_bytes.saturating_add(f.size_bytes);
                if f.is_shared_blob {
                    let others = self.other_owners(&f.path, model_id);
                    if !others.is_empty() {
                        if seen_preserved.insert(f.path.clone()) {
                            shared_bytes_preserved =
                                shared_bytes_preserved.saturating_add(f.size_bytes);
                            shared_files_preserved.push(PreservedSharedItem {
                                path: f.path.to_string_lossy().to_string(),
                                size_bytes: f.size_bytes,
                                referenced_by: others,
                            });
                        }
                        continue;
                    }
                }

                if seen_remove.insert(f.path.clone()) {
                    net_reclaimable_bytes = net_reclaimable_bytes.saturating_add(f.size_bytes);
                    files_to_remove.push(PlannedRemovalItem {
                        path: f.path.to_string_lossy().to_string(),
                        size_bytes: f.size_bytes,
                        is_symlink: false,
                        symlink_target: None,
                    });
                }
            }
        }

        DeletePlan {
            model_id: model_id.to_string(),
            provider: provider.into(),
            mode,
            files_to_remove,
            shared_files_preserved,
            total_model_bytes,
            shared_bytes_preserved,
            net_reclaimable_bytes,
            requires_double_confirm: mode == DeleteMode::CleanComplete,
            uses_provider_api,
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn shared_blobs_with_ref_count_gt_1_are_preserved_and_excluded_from_net_space() {
        let mut graph = BlobRefGraph::new();
        let shared_weights = PathBuf::from("/models/blobs/sha256-shared-weights");
        let shared_template = PathBuf::from("/models/blobs/sha256-template");
        let model_a_manifest = PathBuf::from("/models/manifests/llama3-a");
        let model_a_adapter = PathBuf::from("/models/blobs/sha256-only-a");
        let model_b_manifest = PathBuf::from("/models/manifests/llama3-b");

        graph.register_model(
            "llama3:a",
            vec![
                ModelBlobRef {
                    path: model_a_manifest.clone(),
                    size_bytes: 2_000,
                    is_shared_blob: false,
                    is_symlink: false,
                    symlink_target: None,
                },
                ModelBlobRef {
                    path: shared_weights.clone(),
                    size_bytes: 4_000_000_000,
                    is_shared_blob: true,
                    is_symlink: false,
                    symlink_target: None,
                },
                ModelBlobRef {
                    path: shared_template.clone(),
                    size_bytes: 1_000,
                    is_shared_blob: true,
                    is_symlink: false,
                    symlink_target: None,
                },
                ModelBlobRef {
                    path: model_a_adapter.clone(),
                    size_bytes: 250_000_000,
                    is_shared_blob: true,
                    is_symlink: false,
                    symlink_target: None,
                },
            ],
        );

        graph.register_model(
            "llama3:b",
            vec![
                ModelBlobRef {
                    path: model_b_manifest,
                    size_bytes: 2_000,
                    is_shared_blob: false,
                    is_symlink: false,
                    symlink_target: None,
                },
                ModelBlobRef {
                    path: shared_weights.clone(),
                    size_bytes: 4_000_000_000,
                    is_shared_blob: true,
                    is_symlink: false,
                    symlink_target: None,
                },
                ModelBlobRef {
                    path: shared_template.clone(),
                    size_bytes: 1_000,
                    is_shared_blob: true,
                    is_symlink: false,
                    symlink_target: None,
                },
            ],
        );

        assert_eq!(graph.ref_count(&shared_weights), 2);
        assert_eq!(graph.ref_count(&model_a_adapter), 1);

        let plan = graph.plan_delete("Ollama", "llama3:a", DeleteMode::CleanComplete, false);
        assert!(plan.requires_double_confirm);
        assert_eq!(plan.shared_files_preserved.len(), 2);
        assert_eq!(
            plan.shared_files_preserved[0].referenced_by,
            vec!["llama3:b".to_string()]
        );
        assert_eq!(plan.shared_bytes_preserved, 4_000_001_000);
        assert_eq!(plan.net_reclaimable_bytes, 250_002_000);
        assert_eq!(plan.total_model_bytes, 4_250_003_000);
        assert!(plan
            .files_to_remove
            .iter()
            .any(|f| f.path == model_a_manifest.to_string_lossy()));
        assert!(plan
            .files_to_remove
            .iter()
            .any(|f| f.path == model_a_adapter.to_string_lossy()));
        assert!(!plan
            .files_to_remove
            .iter()
            .any(|f| f.path == shared_weights.to_string_lossy()));
    }
}
