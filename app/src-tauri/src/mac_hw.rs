// Thin delegation shim to `exis-macos::thermal` so AppleSMC/IOKit FFI lives in one crate.
pub(crate) use exis_macos::thermal::{read_cached_hw_or_live, read_fans, refresh_and_cache_hw};
