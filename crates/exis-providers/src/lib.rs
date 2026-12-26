#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod gguf;
pub mod huggingface_mlx;
pub mod lm_studio;
pub mod local_gguf;
pub mod ollama;
pub mod openai_local;
pub mod registry;
pub mod trait_def;
pub mod types;

pub use registry::ProviderRegistry;
pub use trait_def::ModelProvider;
pub use types::{
    DeleteOutcome, ModelArchMetadata, ModelFileEntry, ModelState, NormalizedModel, ProviderKind,
    ProviderStatus, UnifiedModelInventory,
};
