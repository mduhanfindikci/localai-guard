use crate::kv_estimator::KvCachePrecision;
use serde::{Deserialize, Serialize};

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum ProfileId {
    UltraFast,
    LowTokenEconomic,
    Balanced,
    CodeDeepAnalysis,
    QuietCoolFanless,
}

/// Complete engine + prompt/token optimization profile (applied strictly via TransactionEngine).
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OptimizationProfile {
    pub id: ProfileId,
    pub name_tr: String,
    pub name_en: String,
    pub summary_tr: String,
    pub summary_en: String,
    // Engine / Memory layer (Ollama env vars & context trials)
    pub flash_attention: bool,
    pub kv_cache_type: KvCachePrecision,
    pub recommended_context: u32,
    pub keep_alive: String,
    pub max_loaded_models: u32,
    pub num_parallel: u32,
    // Speed & Low-Token layer
    pub num_predict_cap: u32,
    pub cap_reasoning_tokens: bool,
    pub enable_prefix_caching: bool,
    pub system_prompt_template_tr: String,
    pub system_prompt_template_en: String,
    pub target_hardware_note_tr: String,
    pub target_hardware_note_en: String,
}

/// Returns the 5 built-in Apple Silicon speed & token optimization profiles.
pub fn builtin_optimization_profiles() -> Vec<OptimizationProfile> {
    vec![
        OptimizationProfile {
            id: ProfileId::UltraFast,
            name_tr: "Ultra Hızlı".into(),
            name_en: "Ultra Fast".into(),
            summary_tr: "Kısa yanıt tavanı, 4K bağlam, sıcak keep-alive ve Flash Attention ile en düşük ilk yanıt süresi (TTFT).".into(),
            summary_en: "Lowest time-to-first-token (TTFT) with 4K context, short output cap, warm keep-alive, and Flash Attention.".into(),
            flash_attention: true,
            kv_cache_type: KvCachePrecision::Q8_0,
            recommended_context: 4096,
            keep_alive: "15m".into(),
            max_loaded_models: 1,
            num_parallel: 1,
            num_predict_cap: 384,
            cap_reasoning_tokens: true,
            enable_prefix_caching: true,
            system_prompt_template_tr: "Doğrudan, net ve kısa yanıt ver. Gereksiz giriş cümlesi yazma.".into(),
            system_prompt_template_en: "Answer directly and concisely. Omit preamble and filler.".into(),
            target_hardware_note_tr: "Tüm Apple Silicon Mac'ler (günlük hızlı soru-cevap)".into(),
            target_hardware_note_en: "All Apple Silicon Macs (fast interactive Q&A)".into(),
        },
        OptimizationProfile {
            id: ProfileId::LowTokenEconomic,
            name_tr: "Az Token / Ekonomik".into(),
            name_en: "Low Token / Economic".into(),
            summary_tr: "Kısa sistem istemi, öz çıktı tavanı, hibrit düşünme (reasoning) bütçesi kısıtlaması ve önek önbellekleme (prefix caching).".into(),
            summary_en: "Short system prompt template, concise output cap, hybrid reasoning token budget cap, and prefix/prompt caching.".into(),
            flash_attention: true,
            kv_cache_type: KvCachePrecision::Q8_0,
            recommended_context: 4096,
            keep_alive: "15m".into(),
            max_loaded_models: 1,
            num_parallel: 1,
            num_predict_cap: 256,
            cap_reasoning_tokens: true,
            enable_prefix_caching: true,
            system_prompt_template_tr: "En fazla 5 madde veya kısa paragraf ile yanıtla; düşünme adımını minimumda tut.".into(),
            system_prompt_template_en: "Reply in at most 5 bullets or one concise paragraph; keep reasoning minimal.".into(),
            target_hardware_note_tr: "Tekrarlı istemler, düşük enerji ve en az token üretimi".into(),
            target_hardware_note_en: "Repeated system prompts, low energy, minimum token generation".into(),
        },
        OptimizationProfile {
            id: ProfileId::Balanced,
            name_tr: "Dengeli".into(),
            name_en: "Balanced".into(),
            summary_tr: "8K bağlam, q8_0 KV sıkıştırma ve Flash Attention ile kalite-bellek dengesi.".into(),
            summary_en: "Balanced quality and memory footprint with 8K context, q8_0 KV quantization, and Flash Attention.".into(),
            flash_attention: true,
            kv_cache_type: KvCachePrecision::Q8_0,
            recommended_context: 8192,
            keep_alive: "5m".into(),
            max_loaded_models: 1,
            num_parallel: 1,
            num_predict_cap: 1024,
            cap_reasoning_tokens: false,
            enable_prefix_caching: true,
            system_prompt_template_tr: "Açık, doğru ve dengeli ayrıntı düzeyinde yanıt ver.".into(),
            system_prompt_template_en: "Respond clearly and accurately with balanced detail.".into(),
            target_hardware_note_tr: "16 GB+ Apple Silicon Mac'ler için önerilen varsayılan".into(),
            target_hardware_note_en: "Recommended default for 16 GB+ Apple Silicon Macs".into(),
        },
        OptimizationProfile {
            id: ProfileId::CodeDeepAnalysis,
            name_tr: "Kod & Derin Analiz".into(),
            name_en: "Code & Deep Analysis".into(),
            summary_tr: "16K bağlam, Flash Attention ve q8_0 KV ile uzun dosya ve kod incelemesi.".into(),
            summary_en: "16K context, Flash Attention, and q8_0 KV cache for multi-file code review and deep analysis.".into(),
            flash_attention: true,
            kv_cache_type: KvCachePrecision::Q8_0,
            recommended_context: 16384,
            keep_alive: "15m".into(),
            max_loaded_models: 1,
            num_parallel: 1,
            num_predict_cap: 2048,
            cap_reasoning_tokens: false,
            enable_prefix_caching: true,
            system_prompt_template_tr: "Kod örneklerini eksiksiz, kenar durumlarını belirterek ve gereksiz tekrar yapmadan yaz.".into(),
            system_prompt_template_en: "Provide complete code with edge cases and zero unnecessary repetition.".into(),
            target_hardware_note_tr: "24 GB+ RAM veya 7B–14B kod modelleri".into(),
            target_hardware_note_en: "24 GB+ RAM or 7B–14B coding models".into(),
        },
        OptimizationProfile {
            id: ProfileId::QuietCoolFanless,
            name_tr: "Sessiz & Serin (Fansız MacBook Air)".into(),
            name_en: "Quiet & Cool (Fanless MacBook Air)".into(),
            summary_tr: "Termal kısılmayı (throttling) önlemek için 4K bağlam, tek paralel istek ve kısa keep-alive.".into(),
            summary_en: "Prevents sustained thermal throttling with 4K context, single parallel request, and short keep-alive.".into(),
            flash_attention: true,
            kv_cache_type: KvCachePrecision::Q8_0,
            recommended_context: 4096,
            keep_alive: "5m".into(),
            max_loaded_models: 1,
            num_parallel: 1,
            num_predict_cap: 512,
            cap_reasoning_tokens: true,
            enable_prefix_caching: true,
            system_prompt_template_tr: "Kısa ve net yanıt ver; uzun tekrarlı üretimden kaçın.".into(),
            system_prompt_template_en: "Keep replies concise; avoid long repetitive generations.".into(),
            target_hardware_note_tr: "Fansız MacBook Air ve sessiz çalışma önceliği".into(),
            target_hardware_note_en: "Fanless MacBook Air and acoustic/thermal priority".into(),
        },
    ]
}

#[derive(Clone, Debug, PartialEq, Serialize, Deserialize)]
pub struct MeasuredRuntimeSnapshot {
    pub flash_attention: bool,
    pub kv_cache_type: KvCachePrecision,
    pub context_length: u32,
    pub num_parallel: u32,
    pub max_loaded_models: u32,
    pub swap_delta_bytes: u64,
    pub gpu_offload_pct: Option<f64>,
    pub gen_tokens_per_sec: Option<f64>,
    pub cpu_temp_c: Option<f64>,
    pub is_fanless: bool,
    pub is_gguf_format: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Serialize, Deserialize)]
#[serde(rename_all = "snake_case")]
pub enum AdviceSeverity {
    High,
    Medium,
    Low,
}

#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct OptimizationAdvice {
    pub id: String,
    pub severity: AdviceSeverity,
    pub title_tr: String,
    pub title_en: String,
    pub detail_tr: String,
    pub detail_en: String,
    pub env_changes: Vec<(String, String)>,
}

/// Evaluates real measured telemetry/benchmark numbers and returns prioritized, verifiable changes
/// following the "Measure -> Recommend -> Apply -> Re-measure" loop.
pub fn recommend_optimizations(m: &MeasuredRuntimeSnapshot) -> Vec<OptimizationAdvice> {
    let mut out = Vec::new();

    if m.swap_delta_bytes >= 256 * 1024 * 1024 {
        let mb = m.swap_delta_bytes / (1024 * 1024);
        out.push(OptimizationAdvice {
            id: "swap_detected_reduce_footprint".into(),
            severity: AdviceSeverity::High,
            title_tr: format!("Takas (Swap) artışı algılandı (+{mb} MB) — GPU/RAM taşması"),
            title_en: format!("Swap growth detected (+{mb} MB) — GPU/RAM spill"),
            detail_tr: "Bağlamı 4K/8K seviyesine çek, KV önbelleğini q8_0 yap veya daha hafif kuantizasyon / 4-bit MLX sürümüne geç.".into(),
            detail_en: "Reduce context to 4K/8K, enable q8_0 KV cache, or switch to a lighter quantization / 4-bit MLX model.".into(),
            env_changes: vec![
                ("OLLAMA_FLASH_ATTENTION".into(), "1".into()),
                ("OLLAMA_KV_CACHE_TYPE".into(), "q8_0".into()),
                ("OLLAMA_NUM_PARALLEL".into(), "1".into()),
                ("OLLAMA_MAX_LOADED_MODELS".into(), "1".into()),
            ],
        });
    }

    if let Some(gpu_pct) = m.gpu_offload_pct {
        if gpu_pct < 95.0 {
            out.push(OptimizationAdvice {
                id: "partial_gpu_offload".into(),
                severity: AdviceSeverity::High,
                title_tr: format!("Kısmi GPU yüklemesi (%{gpu_pct:.0}) — katmanlar CPU'ya taşıyor"),
                title_en: format!("Partial GPU offload ({gpu_pct:.0}%) — layers spilling to CPU"),
                detail_tr: "Modelin tamamı Metal GPU belleğine sığmıyor. Daha küçük bağlam (4K/8K), q8_0 KV veya daha hafif Q4/MLX kuantizasyonu tok/sn hızını belirgin artırır.".into(),
                detail_en: "Model does not fully fit in Metal GPU memory. Lowering context (4K/8K), enabling q8_0 KV, or using a lighter Q4/MLX quant significantly improves tok/s.".into(),
                env_changes: vec![
                    ("OLLAMA_FLASH_ATTENTION".into(), "1".into()),
                    ("OLLAMA_KV_CACHE_TYPE".into(), "q8_0".into()),
                ],
            });
        }
    }

    if !m.flash_attention || m.kv_cache_type == KvCachePrecision::F16 {
        out.push(OptimizationAdvice {
            id: "enable_flash_and_kv_q8".into(),
            severity: AdviceSeverity::Medium,
            title_tr: "Flash Attention + q8_0 KV önbelleği etkinleştir".into(),
            title_en: "Enable Flash Attention + q8_0 KV cache".into(),
            detail_tr: "Özellikle 4K–16K bağlamda KV belleğini ~%35–45 azaltır ve uzun istem işlemesini hızlandırır.".into(),
            detail_en: "Cuts KV memory by ~35–45% across 4K–16K context and speeds up long prompt evaluation.".into(),
            env_changes: vec![
                ("OLLAMA_FLASH_ATTENTION".into(), "1".into()),
                ("OLLAMA_KV_CACHE_TYPE".into(), "q8_0".into()),
            ],
        });
    }

    if m.num_parallel > 1 || m.max_loaded_models > 1 {
        out.push(OptimizationAdvice {
            id: "single_user_concurrency_cap".into(),
            severity: AdviceSeverity::Medium,
            title_tr: "Tek kullanıcı için paralel istek ve yüklü model sınırını 1 yap".into(),
            title_en: "Cap parallel requests and max loaded models to 1 for single-user Macs".into(),
            detail_tr: "OLLAMA_NUM_PARALLEL=1 ve OLLAMA_MAX_LOADED_MODELS=1 gereksiz KV kopyalarını önler.".into(),
            detail_en: "OLLAMA_NUM_PARALLEL=1 and OLLAMA_MAX_LOADED_MODELS=1 prevent duplicate KV allocations.".into(),
            env_changes: vec![
                ("OLLAMA_NUM_PARALLEL".into(), "1".into()),
                ("OLLAMA_MAX_LOADED_MODELS".into(), "1".into()),
            ],
        });
    }

    if m.is_fanless && m.cpu_temp_c.is_some_and(|t| t >= 82.0) {
        out.push(OptimizationAdvice {
            id: "fanless_thermal_profile".into(),
            severity: AdviceSeverity::Medium,
            title_tr: "Fansız Mac'te yüksek sıcaklık — Sessiz & Serin profiline geç".into(),
            title_en: "High temperature on fanless Mac — switch to Quiet & Cool profile".into(),
            detail_tr: "4K bağlam ve kısa yanıt tavanı sürdürülebilir hızı koruyup termal kısılmayı geciktirir.".into(),
            detail_en: "4K context and concise output caps sustain speed while delaying passive thermal throttling.".into(),
            env_changes: vec![
                ("OLLAMA_KEEP_ALIVE".into(), "5m".into()),
                ("OLLAMA_NUM_PARALLEL".into(), "1".into()),
            ],
        });
    }

    if m.is_gguf_format
        && m.gen_tokens_per_sec
            .is_some_and(|tps| tps > 0.0 && tps < 15.0)
    {
        out.push(OptimizationAdvice {
            id: "consider_apple_silicon_mlx".into(),
            severity: AdviceSeverity::Low,
            title_tr: "Apple Silicon için MLX 4-bit eşdeğerini değerlendir".into(),
            title_en: "Consider an Apple Silicon native MLX 4-bit variant".into(),
            detail_tr: "MLX doğrudan Apple unified memory bant genişliği için optimize edilmiştir; birçok 7B–14B modelde daha yüksek tok/sn sunabilir.".into(),
            detail_en: "MLX is tuned natively for Apple Silicon unified memory bandwidth and often delivers higher tok/s on 7B–14B models.".into(),
            env_changes: Vec::new(),
        });
    }

    out
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn all_five_optimization_profiles_are_defined_with_safe_defaults() {
        let profiles = builtin_optimization_profiles();
        assert_eq!(profiles.len(), 5);
        assert!(profiles.iter().any(|p| p.id == ProfileId::UltraFast));
        assert!(profiles.iter().any(|p| p.id == ProfileId::LowTokenEconomic));
        assert!(profiles.iter().any(|p| p.id == ProfileId::Balanced));
        assert!(profiles.iter().any(|p| p.id == ProfileId::CodeDeepAnalysis));
        assert!(profiles.iter().any(|p| p.id == ProfileId::QuietCoolFanless));
        for p in &profiles {
            assert!(p.flash_attention);
            assert_eq!(p.num_parallel, 1);
            assert!(!p.system_prompt_template_tr.is_empty());
            assert!(!p.system_prompt_template_en.is_empty());
        }
    }

    #[test]
    fn advisor_flags_swap_partial_gpu_and_fanless_heat() {
        let snap = MeasuredRuntimeSnapshot {
            flash_attention: false,
            kv_cache_type: KvCachePrecision::F16,
            context_length: 8192,
            num_parallel: 2,
            max_loaded_models: 2,
            swap_delta_bytes: 512 * 1024 * 1024,
            gpu_offload_pct: Some(72.0),
            gen_tokens_per_sec: Some(9.5),
            cpu_temp_c: Some(86.0),
            is_fanless: true,
            is_gguf_format: true,
        };
        let recs = recommend_optimizations(&snap);
        let ids: Vec<&str> = recs.iter().map(|r| r.id.as_str()).collect();
        assert!(ids.contains(&"swap_detected_reduce_footprint"));
        assert!(ids.contains(&"partial_gpu_offload"));
        assert!(ids.contains(&"enable_flash_and_kv_q8"));
        assert!(ids.contains(&"single_user_concurrency_cap"));
        assert!(ids.contains(&"fanless_thermal_profile"));
        assert!(ids.contains(&"consider_apple_silicon_mlx"));
    }
}
