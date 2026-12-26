#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod memory;
pub mod metric;
pub mod path_guard;
pub mod ref_count;
pub mod thermal;

pub use memory::{compute_memory, compute_reclaimed_bytes, MemoryBreakdown, RawVmCounters};
pub use metric::Metric;
pub use path_guard::{inspect_path, PathGuard, PathGuardError, PathInspection, ValidatedTarget};
pub use ref_count::{
    BlobRefGraph, DeleteMode, DeletePlan, ModelBlobRef, PlannedRemovalItem, PreservedSharedItem,
};
pub use thermal::{
    classify_legacy_helper_meta, is_fan_helper_arg_allowed, FanReading, LegacyHelperAudit,
    TempSensorReading, ThermalCapabilities,
};
