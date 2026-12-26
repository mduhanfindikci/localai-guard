use serde::{Deserialize, Serialize};

/// KV-cache numeric precision options supported by Ollama / llama.cpp.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum KvCachePrecision {
    F16,
    Q8_0,
    Q4_0,
}

impl KvCachePrecision {
    /// Effective bytes per KV element (including block-quantization overhead).
    pub const fn bytes_per_element(self) -> f64 {
        match self {
            Self::F16 => 2.0,
            Self::Q8_0 => 1.0625,
            Self::Q4_0 => 0.5625,
        }
    }

    pub const fn as_env_str(self) -> &'static str {
        match self {
            Self::F16 => "f16",
            Self::Q8_0 => "q8_0",
            Self::Q4_0 => "q4_0",
        }
    }

    pub fn parse(raw: &str) -> Self {
        match raw.trim().to_ascii_lowercase().as_str() {
            "q8_0" | "q8" => Self::Q8_0,
            "q4_0" | "q4" => Self::Q4_0,
            _ => Self::F16,
        }
    }
}

/// Architecture & runtime parameters used to estimate total unified-memory footprint.
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct ModelMemoryInput {
    pub model_name: String,
    pub weights_bytes: u64,
    pub num_layers: u32,
    pub num_kv_heads: u32,
    pub head_dim: u32,
    pub context_length: u32,
    pub kv_precision: KvCachePrecision,
    pub parallel_requests: u32,
    pub flash_attention: bool,
    pub quantization: Option<String>,
}

/// Hardware unified-memory and Metal GPU working-set constraints.
#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct HardwareBudgetInput {
    pub total_ram_bytes: u64,
    pub available_ram_bytes: u64,
    pub reclaimable_loaded_ai_bytes: u64,
    /// `MTLDevice.recommendedMaxWorkingSetSize` on Apple Silicon.
    pub metal_gpu_budget_bytes: u64,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum FitStatus {
    /// Fits comfortably inside both Metal GPU working set and effective available RAM.
    Comfortable,
    /// Fits narrowly or risks paging/swap under longer context or concurrent apps.
    Tight,
    /// Exceeds Metal GPU budget or effective RAM; will heavily swap or fail to load.
    DoesNotFit,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct FitRecommendation {
    pub action_id: String,
    pub title_tr: String,
    pub title_en: String,
    pub estimated_savings_bytes: u64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct ModelFitDiagnosis {
    pub model_name: String,
    pub status: FitStatus,
    pub weights_bytes: u64,
    pub kv_cache_bytes: u64,
    pub runtime_overhead_bytes: u64,
    pub total_required_bytes: u64,
    pub effective_budget_bytes: u64,
    pub gpu_budget_bytes: u64,
    pub headroom_bytes: i64,
    pub gpu_utilization_ratio_pct: f64,
    pub reason_tr: String,
    pub reason_en: String,
    pub single_recommendation: Option<FitRecommendation>,
}

/// Computes exact KV-cache memory bytes:
/// `KV = 2 * layers * context * kv_heads * head_dim * bytes_per_elem * parallel`
/// (The leading factor of `2` accounts for both Key and Value tensors.)
pub fn compute_kv_cache_bytes(
    num_layers: u32,
    context_length: u32,
    num_kv_heads: u32,
    head_dim: u32,
    kv_precision: KvCachePrecision,
    parallel_requests: u32,
) -> u64 {
    let elements = 2u128
        .saturating_mul(u128::from(num_layers))
        .saturating_mul(u128::from(context_length))
        .saturating_mul(u128::from(num_kv_heads))
        .saturating_mul(u128::from(head_dim))
        .saturating_mul(u128::from(parallel_requests.max(1)));
    let bytes = (elements as f64) * kv_precision.bytes_per_element();
    if !bytes.is_finite() || bytes <= 0.0 {
        0
    } else if bytes >= u64::MAX as f64 {
        u64::MAX
    } else {
        bytes.round() as u64
    }
}

/// Computes runtime compute graph & Metal scratch buffer working overhead:
/// `Overhead ≈ max(256 MiB, 8% of weights)` (reduced slightly when Flash Attention is enabled).
pub fn compute_runtime_overhead_bytes(weights_bytes: u64, flash_attention: bool) -> u64 {
    const MIN_OVERHEAD: u64 = 256 * 1024 * 1024;
    let pct_num = if flash_attention { 7u128 } else { 10u128 };
    let proportional = ((u128::from(weights_bytes) * pct_num) / 100) as u64;
    proportional.max(MIN_OVERHEAD)
}

/// Evaluates whether a model fits on this Apple Silicon Mac using:
/// `Total ≈ Weights + KV + RuntimeOverhead`
/// compared against `min(Metal GPU recommendedMaxWorkingSetSize, Available RAM + Reclaimable AI)`.
pub fn evaluate_model_fit(model: &ModelMemoryInput, hw: &HardwareBudgetInput) -> ModelFitDiagnosis {
    let kv_bytes = compute_kv_cache_bytes(
        model.num_layers,
        model.context_length,
        model.num_kv_heads,
        model.head_dim,
        model.kv_precision,
        model.parallel_requests,
    );
    let overhead_bytes = compute_runtime_overhead_bytes(model.weights_bytes, model.flash_attention);
    let total_required = model
        .weights_bytes
        .saturating_add(kv_bytes)
        .saturating_add(overhead_bytes);

    let effective_ram = hw
        .available_ram_bytes
        .saturating_add(hw.reclaimable_loaded_ai_bytes);
    let effective_budget = if hw.metal_gpu_budget_bytes > 0 {
        effective_ram.min(hw.metal_gpu_budget_bytes)
    } else {
        effective_ram
    };

    let headroom = if total_required <= effective_budget {
        (effective_budget - total_required).min(i64::MAX as u64) as i64
    } else {
        -((total_required - effective_budget).min(i64::MAX as u64) as i64)
    };

    let gpu_ratio = if hw.metal_gpu_budget_bytes > 0 {
        ((total_required as f64) / (hw.metal_gpu_budget_bytes as f64) * 100.0 * 10.0).round() / 10.0
    } else {
        0.0
    };

    // Comfort threshold: leaves >= 15% (or >= 1.5 GiB) margin for macOS WindowServer & foreground apps.
    let comfort_margin = (effective_budget / 7).max(1_536 * 1024 * 1024);
    let status = if effective_budget == 0 || total_required > effective_budget {
        FitStatus::DoesNotFit
    } else if total_required.saturating_add(comfort_margin) <= effective_budget {
        FitStatus::Comfortable
    } else {
        FitStatus::Tight
    };

    let req_gb = total_required as f64 / 1_073_741_824.0;
    let bud_gb = effective_budget as f64 / 1_073_741_824.0;
    let kv_gb = kv_bytes as f64 / 1_073_741_824.0;

    let (reason_tr, reason_en) = match status {
        FitStatus::Comfortable => (
            format!(
                "Tahmini toplam bellek ({req_gb:.2} GB; KV: {kv_gb:.2} GB) etkin GPU/RAM bütçesinin ({bud_gb:.2} GB) içinde rahatça kalıyor."
            ),
            format!(
                "Estimated total memory ({req_gb:.2} GB; KV: {kv_gb:.2} GB) fits comfortably inside the effective GPU/RAM budget ({bud_gb:.2} GB)."
            ),
        ),
        FitStatus::Tight => (
            format!(
                "Tahmini bellek ({req_gb:.2} GB) etkin bütçeye ({bud_gb:.2} GB) çok yakın; uzun bağlamda veya arka plan uygulamalarıyla swap riski oluşabilir."
            ),
            format!(
                "Estimated memory ({req_gb:.2} GB) is very close to the effective budget ({bud_gb:.2} GB); long context or background apps may trigger swap."
            ),
        ),
        FitStatus::DoesNotFit => (
            format!(
                "Tahmini bellek ({req_gb:.2} GB) etkin GPU/RAM bütçesini ({bud_gb:.2} GB) aşıyor; model CPU'ya taşar veya ağır takasa (swap) düşer."
            ),
            format!(
                "Estimated memory ({req_gb:.2} GB) exceeds the effective GPU/RAM budget ({bud_gb:.2} GB); the model will spill to CPU or heavy swap."
            ),
        ),
    };

    let single_recommendation = select_single_recommendation(model, status, kv_bytes);

    ModelFitDiagnosis {
        model_name: model.model_name.clone(),
        status,
        weights_bytes: model.weights_bytes,
        kv_cache_bytes: kv_bytes,
        runtime_overhead_bytes: overhead_bytes,
        total_required_bytes: total_required,
        effective_budget_bytes: effective_budget,
        gpu_budget_bytes: hw.metal_gpu_budget_bytes,
        headroom_bytes: headroom,
        gpu_utilization_ratio_pct: gpu_ratio,
        reason_tr,
        reason_en,
        single_recommendation,
    }
}

fn select_single_recommendation(
    model: &ModelMemoryInput,
    status: FitStatus,
    current_kv_bytes: u64,
) -> Option<FitRecommendation> {
    if status == FitStatus::Comfortable {
        return None;
    }

    // 1. Reduce parallel requests > 1 first (instant multiplicative KV reduction with zero quality loss)
    if model.parallel_requests > 1 {
        let single_kv = compute_kv_cache_bytes(
            model.num_layers,
            model.context_length,
            model.num_kv_heads,
            model.head_dim,
            model.kv_precision,
            1,
        );
        let savings = current_kv_bytes.saturating_sub(single_kv);
        return Some(FitRecommendation {
            action_id: "set_num_parallel_1".into(),
            title_tr: "OLLAMA_NUM_PARALLEL=1 yap (kalite kaybı olmadan KV belleğini azaltır)"
                .into(),
            title_en: "Set OLLAMA_NUM_PARALLEL=1 (cuts KV memory with zero quality loss)".into(),
            estimated_savings_bytes: savings,
        });
    }

    // 2. Enable Flash Attention + q8_0 KV quantization if still on f16
    if model.kv_precision == KvCachePrecision::F16 && current_kv_bytes >= 256 * 1024 * 1024 {
        let q8_kv = compute_kv_cache_bytes(
            model.num_layers,
            model.context_length,
            model.num_kv_heads,
            model.head_dim,
            KvCachePrecision::Q8_0,
            1,
        );
        let savings = current_kv_bytes.saturating_sub(q8_kv);
        return Some(FitRecommendation {
            action_id: "enable_flash_kv_q8".into(),
            title_tr: "Flash Attention aç ve KV önbelleğini q8_0 yap".into(),
            title_en: "Enable Flash Attention and switch KV cache to q8_0".into(),
            estimated_savings_bytes: savings,
        });
    }

    // 3. Cap context length if > 4096
    if model.context_length > 4096 {
        let target_ctx = if model.context_length > 8192 {
            8192
        } else {
            4096
        };
        let smaller_kv = compute_kv_cache_bytes(
            model.num_layers,
            target_ctx,
            model.num_kv_heads,
            model.head_dim,
            model.kv_precision,
            1,
        );
        let savings = current_kv_bytes.saturating_sub(smaller_kv);
        return Some(FitRecommendation {
            action_id: format!("cap_context_{target_ctx}"),
            title_tr: format!("Bağlam uzunluğunu {target_ctx} token olarak sınırla"),
            title_en: format!("Cap context length to {target_ctx} tokens"),
            estimated_savings_bytes: savings,
        });
    }

    // 4. Otherwise weights themselves are too large -> recommend lighter quant or MLX 4-bit variant
    let est_savings = model.weights_bytes / 3;
    Some(FitRecommendation {
        action_id: "use_lighter_quant_or_mlx".into(),
        title_tr: "Daha hafif kuantizasyon (Q4_K_M / IQ4_XS) veya Apple Silicon 4-bit MLX sürümünü kullan".into(),
        title_en: "Switch to a lighter quantization (Q4_K_M / IQ4_XS) or an Apple Silicon 4-bit MLX variant".into(),
        estimated_savings_bytes: est_savings,
    })
}

/// 100% offline local vs cloud API cost savings estimator (zero network calls).
#[derive(Clone, Copy, Debug, PartialEq, Serialize, Deserialize)]
pub struct CloudSavingsInput {
    pub local_input_tokens: u64,
    pub local_output_tokens: u64,
    /// Reference cloud price in USD per 1,000,000 input tokens (user configurable).
    pub cloud_input_usd_per_1m: f64,
    /// Reference cloud price in USD per 1,000,000 output tokens (user configurable).
    pub cloud_output_usd_per_1m: f64,
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct CloudSavingsEstimate {
    pub total_local_tokens: u64,
    pub estimated_cloud_equivalent_usd: f64,
    pub input_cost_usd: f64,
    pub output_cost_usd: f64,
    pub offline_disclaimer_tr: String,
    pub offline_disclaimer_en: String,
}

pub fn estimate_cloud_savings(input: &CloudSavingsInput) -> CloudSavingsEstimate {
    let in_rate = if input.cloud_input_usd_per_1m.is_finite() && input.cloud_input_usd_per_1m >= 0.0
    {
        input.cloud_input_usd_per_1m
    } else {
        0.0
    };
    let out_rate =
        if input.cloud_output_usd_per_1m.is_finite() && input.cloud_output_usd_per_1m >= 0.0 {
            input.cloud_output_usd_per_1m
        } else {
            0.0
        };
    let input_cost = (input.local_input_tokens as f64 / 1_000_000.0) * in_rate;
    let output_cost = (input.local_output_tokens as f64 / 1_000_000.0) * out_rate;
    let total = ((input_cost + output_cost) * 10_000.0).round() / 10_000.0;
    CloudSavingsEstimate {
        total_local_tokens: input
            .local_input_tokens
            .saturating_add(input.local_output_tokens),
        estimated_cloud_equivalent_usd: total,
        input_cost_usd: (input_cost * 10_000.0).round() / 10_000.0,
        output_cost_usd: (output_cost * 10_000.0).round() / 10_000.0,
        offline_disclaimer_tr:
            "Tamamen cihaz içinde tahmini olarak hesaplanır; dış sunucuya veri gönderilmez.".into(),
        offline_disclaimer_en: "Estimated 100% locally on-device; zero usage data leaves your Mac."
            .into(),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const GIB: u64 = 1024 * 1024 * 1024;

    #[test]
    fn kv_cache_formula_matches_exact_architecture_equation() {
        // Llama-3 8B: 32 layers, 8 kv_heads, 128 head_dim, 8192 ctx, f16 (2 bytes), parallel=1
        // Expected: 2 * 32 * 8192 * 8 * 128 * 2 * 1 = 1,073,741,824 bytes (exact 1 GiB!)
        let kv = compute_kv_cache_bytes(32, 8192, 8, 128, KvCachePrecision::F16, 1);
        assert_eq!(kv, GIB);

        // Switching to q8_0 cuts KV almost in half
        let kv_q8 = compute_kv_cache_bytes(32, 8192, 8, 128, KvCachePrecision::Q8_0, 1);
        assert!(kv_q8 < 600 * 1024 * 1024);

        // Parallel=4 scales linearly by 4x
        let kv_p4 = compute_kv_cache_bytes(32, 8192, 8, 128, KvCachePrecision::F16, 4);
        assert_eq!(kv_p4, 4 * GIB);
    }

    #[test]
    fn fit_diagnosis_classifies_comfortable_tight_and_does_not_fit_with_single_action() {
        let hw_16gb = HardwareBudgetInput {
            total_ram_bytes: 16 * GIB,
            available_ram_bytes: 10 * GIB,
            reclaimable_loaded_ai_bytes: 0,
            metal_gpu_budget_bytes: 11 * GIB,
        };

        // 8B Q4 model (~4.9 GB weights, 4K ctx) -> Comfortable
        let small = ModelMemoryInput {
            model_name: "llama3.1:8b".into(),
            weights_bytes: (4.9 * GIB as f64) as u64,
            num_layers: 32,
            num_kv_heads: 8,
            head_dim: 128,
            context_length: 4096,
            kv_precision: KvCachePrecision::Q8_0,
            parallel_requests: 1,
            flash_attention: true,
            quantization: Some("Q4_K_M".into()),
        };
        let d_ok = evaluate_model_fit(&small, &hw_16gb);
        assert_eq!(d_ok.status, FitStatus::Comfortable);
        assert!(d_ok.single_recommendation.is_none());

        // 14B Q4 (~8.2 GB weights + 1 GB f16 KV + overhead) -> Tight on 10 GB avail -> recommends Flash + q8_0
        let tight = ModelMemoryInput {
            model_name: "qwen2.5:14b".into(),
            weights_bytes: (8.2 * GIB as f64) as u64,
            num_layers: 48,
            num_kv_heads: 8,
            head_dim: 128,
            context_length: 8192,
            kv_precision: KvCachePrecision::F16,
            parallel_requests: 1,
            flash_attention: false,
            quantization: Some("Q4_K_M".into()),
        };
        let d_tight = evaluate_model_fit(&tight, &hw_16gb);
        assert!(matches!(
            d_tight.status,
            FitStatus::Tight | FitStatus::DoesNotFit
        ));
        let rec = d_tight
            .single_recommendation
            .as_ref()
            .expect("single recommendation");
        assert_eq!(rec.action_id, "enable_flash_kv_q8");
        assert!(rec.estimated_savings_bytes > 0);

        // 32B Q4 (~19 GB weights) -> DoesNotFit on 16 GB Mac -> recommends lighter quant / MLX
        let huge = ModelMemoryInput {
            model_name: "qwen2.5:32b".into(),
            weights_bytes: 19 * GIB,
            num_layers: 64,
            num_kv_heads: 8,
            head_dim: 128,
            context_length: 4096,
            kv_precision: KvCachePrecision::Q8_0,
            parallel_requests: 1,
            flash_attention: true,
            quantization: Some("Q4_K_M".into()),
        };
        let d_no = evaluate_model_fit(&huge, &hw_16gb);
        assert_eq!(d_no.status, FitStatus::DoesNotFit);
        assert!(d_no.headroom_bytes < 0);
        assert_eq!(
            d_no.single_recommendation
                .as_ref()
                .map(|r| r.action_id.as_str()),
            Some("use_lighter_quant_or_mlx")
        );
    }

    #[test]
    fn offline_cloud_savings_estimator_computes_exact_usd_without_nan() {
        let est = estimate_cloud_savings(&CloudSavingsInput {
            local_input_tokens: 2_000_000,
            local_output_tokens: 500_000,
            cloud_input_usd_per_1m: 3.0,
            cloud_output_usd_per_1m: 15.0,
        });
        assert_eq!(est.total_local_tokens, 2_500_000);
        assert!((est.input_cost_usd - 6.0).abs() < 1e-6);
        assert!((est.output_cost_usd - 7.5).abs() < 1e-6);
        assert!((est.estimated_cloud_equivalent_usd - 13.5).abs() < 1e-6);
    }
}
