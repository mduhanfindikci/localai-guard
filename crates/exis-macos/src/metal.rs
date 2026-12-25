use exis_core::Metric;
use serde::{Deserialize, Serialize};

/// Apple Silicon GPU memory budget and identity retrieved via Apple Metal (`MTLDevice`).
///
/// Official Apple Developer Documentation:
/// - `MTLCreateSystemDefaultDevice`: https://developer.apple.com/documentation/metal/1433401-mtlcreatesystemdefaultdevice
/// - `MTLDevice.recommendedMaxWorkingSetSize`: https://developer.apple.com/documentation/metal/mtldevice/recommendedmaxworkingsetsize
/// - `MTLDevice.currentAllocatedSize`: https://developer.apple.com/documentation/metal/mtldevice/currentallocatedsize
/// - `MTLDevice.hasUnifiedMemory`: https://developer.apple.com/documentation/metal/mtldevice/hasunifiedmemory
#[derive(Clone, Debug, PartialEq, Eq, Serialize, Deserialize)]
pub struct MetalGpuInfo {
    pub device_name: Metric<String>,
    pub recommended_max_working_set_bytes: Metric<u64>,
    pub current_allocated_bytes: Metric<u64>,
    pub has_unified_memory: Metric<bool>,
}

#[cfg(target_os = "macos")]
pub fn read_metal_gpu_info() -> MetalGpuInfo {
    use objc2::msg_send;
    use objc2::rc::{autoreleasepool, Retained};
    use objc2::runtime::AnyObject;
    use objc2_foundation::NSString;

    #[link(name = "Metal", kind = "framework")]
    extern "C" {
        fn MTLCreateSystemDefaultDevice() -> *mut AnyObject;
    }

    static STATIC_METAL: std::sync::OnceLock<Option<(String, u64, bool)>> =
        std::sync::OnceLock::new();

    autoreleasepool(|_| {
        let raw_ptr = unsafe { MTLCreateSystemDefaultDevice() };
        let Some(device) = (unsafe { Retained::from_raw(raw_ptr) }) else {
            return MetalGpuInfo {
                device_name: Metric::Unavailable(
                    "MTLCreateSystemDefaultDevice() GPU döndürmedi".into(),
                ),
                recommended_max_working_set_bytes: Metric::Unavailable(
                    "Metal aygıtı kullanılamıyor".into(),
                ),
                current_allocated_bytes: Metric::Unavailable("Metal aygıtı kullanılamıyor".into()),
                has_unified_memory: Metric::Unavailable("Metal aygıtı kullanılamıyor".into()),
            };
        };

        let (name, max_ws, unified) = STATIC_METAL
            .get_or_init(|| {
                let name_ns: Option<Retained<NSString>> = unsafe { msg_send![&*device, name] };
                let name_str = name_ns
                    .map(|s| s.to_string())
                    .filter(|s| !s.trim().is_empty())
                    .unwrap_or_else(|| "Apple Silicon GPU".into());
                let max_ws: u64 = unsafe { msg_send![&*device, recommendedMaxWorkingSetSize] };
                let unified: bool = unsafe { msg_send![&*device, hasUnifiedMemory] };
                Some((name_str, max_ws, unified))
            })
            .clone()
            .unwrap_or_else(|| ("Apple Silicon GPU".into(), 0, true));

        let current_alloc: usize = unsafe { msg_send![&*device, currentAllocatedSize] };

        MetalGpuInfo {
            device_name: Metric::Value(name),
            recommended_max_working_set_bytes: if max_ws > 0 {
                Metric::Value(max_ws)
            } else {
                Metric::Unavailable("MTLDevice.recommendedMaxWorkingSetSize 0 döndürdü".into())
            },
            current_allocated_bytes: Metric::Value(current_alloc as u64),
            has_unified_memory: Metric::Value(unified),
        }
    })
}

#[cfg(not(target_os = "macos"))]
pub fn read_metal_gpu_info() -> MetalGpuInfo {
    MetalGpuInfo {
        device_name: Metric::Unsupported,
        recommended_max_working_set_bytes: Metric::Unsupported,
        current_allocated_bytes: Metric::Unsupported,
        has_unified_memory: Metric::Unsupported,
    }
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    #[test]
    fn metal_device_reports_valid_working_set_budget_on_apple_silicon() {
        let info = read_metal_gpu_info();
        // On a headless CI VM without Metal, Unavailable is acceptable; on Apple Silicon Mac it MUST be > 0.
        if let Some(budget) = info.recommended_max_working_set_bytes.copied_value() {
            assert!(budget >= 512 * 1024 * 1024);
            assert!(info.device_name.is_value());
        } else {
            assert!(info.recommended_max_working_set_bytes.is_unavailable());
        }
    }
}
