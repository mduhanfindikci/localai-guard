use crate::types::{
    DeleteOutcome, ModelArchMetadata, NormalizedModel, ProviderKind, ProviderStatus,
};
use exis_core::ref_count::{DeleteMode, DeletePlan};
use std::path::PathBuf;

/// Common interface implemented by every local AI model provider in EXIS.
pub trait ModelProvider: Send + Sync {
    fn kind(&self) -> ProviderKind;
    fn detect(&self) -> ProviderStatus;
    fn allowlisted_roots(&self) -> Vec<PathBuf>;
    fn list_installed(&self) -> Vec<NormalizedModel>;
    fn list_loaded(&self) -> Vec<NormalizedModel>;
    fn inspect_metadata(&self, model_id: &str) -> Option<ModelArchMetadata>;
    fn unload(&self, model_id: &str) -> Result<bool, String>;
    fn plan_delete(&self, model_id: &str, mode: DeleteMode) -> Result<DeletePlan, String>;
    fn apply_delete(
        &self,
        model_id: &str,
        mode: DeleteMode,
        confirmed: bool,
        second_confirm: bool,
    ) -> Result<DeleteOutcome, String>;
    /// Returns a loopback-only inference endpoint URL suitable for `exis-bench`, if supported.
    fn bench_endpoint(&self, _model_id: &str) -> Option<String> {
        None
    }
}
