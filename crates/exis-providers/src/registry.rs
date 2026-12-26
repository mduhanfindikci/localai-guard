use crate::huggingface_mlx::HuggingFaceMlxProvider;
use crate::lm_studio::LmStudioProvider;
use crate::local_gguf::LocalGgufProvider;
use crate::ollama::OllamaProvider;
use crate::openai_local::LocalOpenAiProvider;
use crate::trait_def::ModelProvider;
use crate::types::{
    DeleteOutcome, ModelArchMetadata, ModelState, ProviderKind, UnifiedModelInventory,
};
use exis_core::path_guard::PathGuard;
use exis_core::ref_count::{DeleteMode, DeletePlan};
use std::collections::BTreeSet;
use std::path::{Path, PathBuf};

pub struct ProviderRegistry {
    providers: Vec<Box<dyn ModelProvider>>,
}

impl ProviderRegistry {
    pub fn default_local(extra_user_dirs: Vec<PathBuf>) -> Self {
        Self {
            providers: vec![
                Box::new(OllamaProvider::default_local()),
                Box::new(LmStudioProvider::default_local()),
                Box::new(HuggingFaceMlxProvider::default_local()),
                Box::new(LocalGgufProvider::default_local(extra_user_dirs)),
                Box::new(LocalOpenAiProvider::default_local()),
            ],
        }
    }

    pub fn from_providers(providers: Vec<Box<dyn ModelProvider>>) -> Self {
        Self { providers }
    }

    fn find(&self, kind: ProviderKind) -> Option<&dyn ModelProvider> {
        self.providers
            .iter()
            .find(|p| p.kind() == kind)
            .map(AsRef::as_ref)
    }

    pub fn combined_path_guard(&self) -> PathGuard {
        let roots: Vec<PathBuf> = self
            .providers
            .iter()
            .flat_map(|p| p.allowlisted_roots())
            .collect();
        PathGuard::new(roots)
    }

    pub fn collect_inventory(&self) -> UnifiedModelInventory {
        let mut statuses = Vec::with_capacity(self.providers.len());
        let mut models = Vec::new();
        for p in &self.providers {
            statuses.push(p.detect());
            models.extend(p.list_installed());
        }

        let mut unique_paths: BTreeSet<String> = BTreeSet::new();
        let mut unique_disk_bytes = 0u64;
        let mut total_disk_bytes = 0u64;
        let mut loaded_count = 0usize;

        for m in &models {
            if m.state == ModelState::Loaded {
                loaded_count += 1;
            }
            total_disk_bytes = total_disk_bytes.saturating_add(m.total_size_bytes);
            if m.files.is_empty() {
                unique_disk_bytes = unique_disk_bytes.saturating_add(m.total_size_bytes);
            } else {
                for f in &m.files {
                    if !f.is_symlink && unique_paths.insert(f.path.clone()) {
                        unique_disk_bytes = unique_disk_bytes.saturating_add(f.size_bytes);
                    }
                }
            }
        }

        models.sort_by(|a, b| {
            let a_loaded = a.state == ModelState::Loaded;
            let b_loaded = b.state == ModelState::Loaded;
            b_loaded
                .cmp(&a_loaded)
                .then_with(|| b.total_size_bytes.cmp(&a.total_size_bytes))
        });

        UnifiedModelInventory {
            providers: statuses,
            models,
            total_disk_bytes,
            unique_disk_bytes,
            loaded_count,
        }
    }

    pub fn inspect_metadata(
        &self,
        kind: ProviderKind,
        model_id: &str,
    ) -> Option<ModelArchMetadata> {
        self.find(kind)?.inspect_metadata(model_id)
    }

    pub fn unload(&self, kind: ProviderKind, model_id: &str) -> Result<bool, String> {
        let prov = self
            .find(kind)
            .ok_or_else(|| format!("Sağlayıcı bulunamadı: {:?}", kind))?;
        prov.unload(model_id)
    }

    pub fn plan_delete(
        &self,
        kind: ProviderKind,
        model_id: &str,
        mode: DeleteMode,
    ) -> Result<DeletePlan, String> {
        let prov = self
            .find(kind)
            .ok_or_else(|| format!("Sağlayıcı bulunamadı: {:?}", kind))?;
        prov.plan_delete(model_id, mode)
    }

    pub fn apply_delete(
        &self,
        kind: ProviderKind,
        model_id: &str,
        mode: DeleteMode,
        confirmed: bool,
        second_confirm: bool,
    ) -> Result<DeleteOutcome, String> {
        let prov = self
            .find(kind)
            .ok_or_else(|| format!("Sağlayıcı bulunamadı: {:?}", kind))?;
        prov.apply_delete(model_id, mode, confirmed, second_confirm)
    }

    pub fn reveal_validated_path(&self, raw_path: &str) -> Result<(), String> {
        let guard = self.combined_path_guard();
        let validated = guard
            .validate_target(Path::new(raw_path))
            .map_err(|e| format!("PathGuard reddetti: {e}"))?;
        exis_macos::reveal_in_finder(&validated.path)
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::local_gguf::LocalGgufProvider;
    use std::fs;

    #[test]
    fn registry_enforces_path_guard_and_double_confirm_clean_delete() {
        let dir = std::env::temp_dir().join(format!("exis-reg-test-{}", std::process::id()));
        let _ = fs::remove_dir_all(&dir);
        let root = dir.join("models");
        fs::create_dir_all(&root).expect("mkdir");

        // Build a valid minimal GGUF v3 file
        let model_path = root.join("tiny-q4_k_m.gguf");
        let mut bytes = Vec::new();
        bytes.extend_from_slice(b"GGUF");
        bytes.extend_from_slice(&3u32.to_le_bytes());
        bytes.extend_from_slice(&0u64.to_le_bytes());
        bytes.extend_from_slice(&0u64.to_le_bytes());
        fs::write(&model_path, &bytes).expect("write gguf");

        let reg =
            ProviderRegistry::from_providers(vec![Box::new(LocalGgufProvider::with_roots(vec![
                ("User Folder".into(), root.clone()),
            ]))]);

        let inv = reg.collect_inventory();
        assert_eq!(inv.models.len(), 1);
        let id = inv.models[0].id.clone();

        // Reveal outside allowlist must fail closed via PathGuard
        assert!(reg.reveal_validated_path("/etc/hosts").is_err());

        // Plan clean delete succeeds and calculates exact net bytes
        let plan = reg
            .plan_delete(ProviderKind::LocalGguf, &id, DeleteMode::CleanComplete)
            .expect("plan");
        assert_eq!(plan.net_reclaimable_bytes, bytes.len() as u64);

        // CleanComplete without second confirmation MUST fail closed
        assert!(reg
            .apply_delete(
                ProviderKind::LocalGguf,
                &id,
                DeleteMode::CleanComplete,
                true,
                false
            )
            .is_err());
        assert!(model_path.exists());

        // With explicit double confirmation it removes the model cleanly
        let out = reg
            .apply_delete(
                ProviderKind::LocalGguf,
                &id,
                DeleteMode::CleanComplete,
                true,
                true,
            )
            .expect("clean delete");
        assert_eq!(out.removed_paths.len(), 1);
        assert!(!model_path.exists());

        let _ = fs::remove_dir_all(&dir);
    }
}
