use crate::kv_estimator::{
    compute_kv_cache_bytes, compute_runtime_overhead_bytes, KvCachePrecision,
};
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum CacheCategoryId {
    XcodeDerivedData,
    XcodeDeviceSupport,
    HomebrewCache,
    CargoCache,
    NodePackageCaches,
    PythonPackageCaches,
    AiTempCaches,
    UserAppCaches,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct CacheCategoryReport {
    pub id: CacheCategoryId,
    pub name_tr: String,
    pub name_en: String,
    pub description_tr: String,
    pub description_en: String,
    pub paths: Vec<String>,
    pub size_bytes: u64,
    pub item_count: usize,
    pub exists: bool,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LargeFileEntry {
    pub name: String,
    pub path: String,
    pub folder_label: String,
    pub size_bytes: u64,
    pub modified_epoch: Option<u64>,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct InstalledAppEntry {
    pub name: String,
    pub bundle_id: Option<String>,
    pub app_path: String,
    pub app_size_bytes: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct LeftoverItem {
    pub location_label: String,
    pub path: String,
    pub size_bytes: u64,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct AppLeftoverPlan {
    pub app_name: String,
    pub bundle_id: Option<String>,
    pub app_path: String,
    pub leftovers: Vec<LeftoverItem>,
    pub total_reclaimable_bytes: u64,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageOverview {
    pub categories: Vec<CacheCategoryReport>,
    pub total_cache_bytes: u64,
    pub large_files: Vec<LargeFileEntry>,
    pub total_large_files_bytes: u64,
    pub installed_apps: Vec<InstalledAppEntry>,
}

#[derive(Clone, Debug, Default, PartialEq, Eq, Serialize, Deserialize)]
pub struct StorageCleanupResult {
    pub trashed_paths: Vec<String>,
    pub skipped_paths: Vec<String>,
    pub reclaimed_bytes: u64,
}

/// Interactive KV & Context comparison row for GGUF Q4_K_M vs. Apple Silicon MLX 4-bit.
#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct KvScenarioRow {
    pub context_length: u32,
    pub gguf_total_bytes: u64,
    pub mlx_total_bytes: u64,
    pub kv_bytes: u64,
    pub gguf_fits: bool,
    pub mlx_fits: bool,
}

/// Computes a side-by-side GGUF Q4_K_M vs. MLX 4-bit memory table across 4K, 8K, 16K, 32K contexts.
pub fn compute_kv_comparison_matrix(
    weights_bytes: u64,
    num_layers: u32,
    num_kv_heads: u32,
    head_dim: u32,
    kv_precision: KvCachePrecision,
    effective_budget_bytes: u64,
) -> Vec<KvScenarioRow> {
    // MLX 4-bit quantized weights typically save ~6% memory & lower Metal scratch overhead vs GGUF Q4_K_M
    let mlx_weights = ((u128::from(weights_bytes) * 94) / 100) as u64;
    let gguf_overhead = compute_runtime_overhead_bytes(weights_bytes, true);
    let mlx_overhead = ((u128::from(gguf_overhead) * 85) / 100) as u64;

    [4096u32, 8192, 16384, 32768]
        .into_iter()
        .map(|ctx| {
            let kv_bytes =
                compute_kv_cache_bytes(num_layers, ctx, num_kv_heads, head_dim, kv_precision, 1);
            let gguf_total = weights_bytes
                .saturating_add(kv_bytes)
                .saturating_add(gguf_overhead);
            let mlx_total = mlx_weights
                .saturating_add(kv_bytes)
                .saturating_add(mlx_overhead);
            KvScenarioRow {
                context_length: ctx,
                gguf_total_bytes: gguf_total,
                mlx_total_bytes: mlx_total,
                kv_bytes,
                gguf_fits: effective_budget_bytes > 0 && gguf_total <= effective_budget_bytes,
                mlx_fits: effective_budget_bytes > 0 && mlx_total <= effective_budget_bytes,
            }
        })
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn kv_comparison_matrix_grows_monotonically_with_context() {
        const GIB: u64 = 1024 * 1024 * 1024;
        let rows =
            compute_kv_comparison_matrix(5 * GIB, 32, 8, 128, KvCachePrecision::Q8_0, 10 * GIB);
        assert_eq!(rows.len(), 4);
        assert!(rows[0].kv_bytes < rows[1].kv_bytes);
        assert!(rows[1].kv_bytes < rows[2].kv_bytes);
        assert!(rows[2].kv_bytes < rows[3].kv_bytes);
        assert!(rows[0].mlx_total_bytes < rows[0].gguf_total_bytes);
        assert!(rows[0].gguf_fits);
    }
}
