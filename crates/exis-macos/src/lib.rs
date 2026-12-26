#![cfg_attr(not(test), deny(clippy::unwrap_used, clippy::expect_used))]

pub mod battery;
pub mod launch_agents;
pub mod legacy_helper;
pub mod metal;
pub mod paths;
pub mod storage;
pub mod thermal;
pub mod trash;
pub mod uninstaller;
pub mod vm_stats;

pub use battery::{parse_ioreg_battery_output, read_battery_health};
pub use launch_agents::{list_user_launch_agents, toggle_user_launch_agent};
pub use legacy_helper::{audit_legacy_fan_helper, audit_legacy_fan_helper_at, HELPER_INSTALL_PATH};
pub use metal::{read_metal_gpu_info, MetalGpuInfo};
pub use paths::ExisPaths;
pub use storage::{
    reveal_validated_storage_path, scan_app_leftovers, scan_storage_overview,
    storage_cleanup_allowlist, trash_storage_paths,
};
pub use thermal::{
    read_cached_hw_or_live, read_fans, read_temp_sensors, refresh_and_cache_hw, HardwareSnapshot,
};
pub use trash::{move_to_trash, reveal_in_finder};
pub use uninstaller::{
    apply_exis_uninstall, plan_exis_uninstall, UninstallPathItem, UninstallPlan, UninstallReport,
    UninstallRequest,
};
pub use vm_stats::{
    read_memory_pressure_level, read_sysctl_string, read_sysctl_u32, read_system_memory,
};
