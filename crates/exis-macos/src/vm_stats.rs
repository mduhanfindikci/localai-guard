use exis_core::memory::{compute_memory, MemoryBreakdown, RawVmCounters};
use exis_core::Metric;
use std::ffi::CStr;

#[cfg(target_os = "macos")]
fn mach_host_port() -> libc::mach_port_t {
    extern "C" {
        fn mach_host_self() -> libc::mach_port_t;
    }
    static HOST_PORT: std::sync::OnceLock<libc::mach_port_t> = std::sync::OnceLock::new();
    // Acquire once for the lifetime of the process so repeated 1Hz reads never leak Mach send rights.
    *HOST_PORT.get_or_init(|| unsafe { mach_host_self() })
}

#[cfg(target_os = "macos")]
pub fn read_sysctl_u32(key: &CStr) -> Option<u32> {
    let mut val: u32 = 0;
    let mut len = std::mem::size_of::<u32>();
    let rc = unsafe {
        libc::sysctlbyname(
            key.as_ptr(),
            (&mut val as *mut u32).cast::<libc::c_void>(),
            &mut len,
            std::ptr::null_mut(),
            0,
        )
    };
    if rc == 0 && len == std::mem::size_of::<u32>() {
        Some(val)
    } else {
        None
    }
}

#[cfg(not(target_os = "macos"))]
pub fn read_sysctl_u32(_key: &CStr) -> Option<u32> {
    None
}

#[cfg(target_os = "macos")]
fn read_sysctl_u64(key: &CStr) -> Option<u64> {
    let mut val: u64 = 0;
    let mut len = std::mem::size_of::<u64>();
    let rc = unsafe {
        libc::sysctlbyname(
            key.as_ptr(),
            (&mut val as *mut u64).cast::<libc::c_void>(),
            &mut len,
            std::ptr::null_mut(),
            0,
        )
    };
    if rc == 0 && len == std::mem::size_of::<u64>() {
        Some(val)
    } else {
        None
    }
}

#[cfg(target_os = "macos")]
pub fn read_sysctl_string(key: &CStr) -> Option<String> {
    let mut len: usize = 0;
    let rc = unsafe {
        libc::sysctlbyname(
            key.as_ptr(),
            std::ptr::null_mut(),
            &mut len,
            std::ptr::null_mut(),
            0,
        )
    };
    if rc != 0 || len == 0 || len > 4096 {
        return None;
    }
    let mut buf = vec![0u8; len];
    let rc2 = unsafe {
        libc::sysctlbyname(
            key.as_ptr(),
            buf.as_mut_ptr().cast::<libc::c_void>(),
            &mut len,
            std::ptr::null_mut(),
            0,
        )
    };
    if rc2 != 0 {
        return None;
    }
    while buf.last() == Some(&0) {
        buf.pop();
    }
    let s = String::from_utf8_lossy(&buf).trim().to_string();
    if s.is_empty() {
        None
    } else {
        Some(s)
    }
}

#[cfg(not(target_os = "macos"))]
pub fn read_sysctl_string(_key: &CStr) -> Option<String> {
    None
}

#[cfg(target_os = "macos")]
fn read_swap_usage_native() -> (u64, u64) {
    let mut xsw = unsafe { std::mem::zeroed::<libc::xsw_usage>() };
    let mut len = std::mem::size_of::<libc::xsw_usage>();
    let rc = unsafe {
        libc::sysctlbyname(
            c"vm.swapusage".as_ptr(),
            (&mut xsw as *mut libc::xsw_usage).cast::<libc::c_void>(),
            &mut len,
            std::ptr::null_mut(),
            0,
        )
    };
    if rc == 0 && len == std::mem::size_of::<libc::xsw_usage>() {
        (xsw.xsu_used, xsw.xsu_total)
    } else {
        (0, 0)
    }
}

#[cfg(target_os = "macos")]
fn read_raw_vm_counters() -> Result<RawVmCounters, String> {
    let total_bytes = read_sysctl_u64(c"hw.memsize")
        .filter(|&v| v > 0)
        .ok_or_else(|| "sysctl hw.memsize okunamadı".to_string())?;

    let page_size_raw = unsafe { libc::sysconf(libc::_SC_PAGESIZE) };
    let page_size = u64::try_from(page_size_raw)
        .ok()
        .filter(|&p| p > 0)
        .ok_or_else(|| "sysconf(_SC_PAGESIZE) geçersiz değer döndürdü".to_string())?;

    let mut stat = unsafe { std::mem::zeroed::<libc::vm_statistics64>() };
    let mut count = libc::HOST_VM_INFO64_COUNT;
    let kr = unsafe {
        libc::host_statistics64(
            mach_host_port(),
            libc::HOST_VM_INFO64,
            (&mut stat as *mut libc::vm_statistics64).cast::<libc::integer_t>(),
            &mut count,
        )
    };
    if kr != libc::KERN_SUCCESS {
        return Err(format!("host_statistics64(HOST_VM_INFO64) hata kodu: {kr}"));
    }

    let (swap_used_bytes, swap_total_bytes) = read_swap_usage_native();

    Ok(RawVmCounters {
        total_bytes,
        page_size,
        internal_pages: u64::from(stat.internal_page_count),
        purgeable_pages: u64::from(stat.purgeable_count),
        wired_pages: u64::from(stat.wire_count),
        compressor_pages: u64::from(stat.compressor_page_count),
        external_pages: u64::from(stat.external_page_count),
        free_pages: u64::from(stat.free_count),
        active_pages: u64::from(stat.active_count),
        inactive_pages: u64::from(stat.inactive_count),
        speculative_pages: u64::from(stat.speculative_count),
        swap_used_bytes,
        swap_total_bytes,
    })
}

/// Single authoritative macOS memory reader backed by Mach `host_statistics64(HOST_VM_INFO64)`
/// and `exis_core::memory::compute_memory()`.
#[cfg(target_os = "macos")]
pub fn read_system_memory() -> Metric<MemoryBreakdown> {
    match read_raw_vm_counters() {
        Ok(raw) => compute_memory(&raw),
        Err(reason) => Metric::Unavailable(reason),
    }
}

#[cfg(not(target_os = "macos"))]
pub fn read_system_memory() -> Metric<MemoryBreakdown> {
    Metric::Unsupported
}

/// Reads macOS kernel VM memory pressure level (`1=Normal, 2=Warning, 4=Critical`).
#[cfg(target_os = "macos")]
pub fn read_memory_pressure_level() -> Metric<u32> {
    match read_sysctl_u32(c"kern.memorystatus_vm_pressure_level") {
        Some(v @ (1 | 2 | 4)) => Metric::Value(v),
        Some(other) => Metric::Unavailable(format!("Bilinmeyen bellek baskısı kodu: {other}")),
        None => Metric::Unavailable("kern.memorystatus_vm_pressure_level okunamadı".into()),
    }
}

#[cfg(not(target_os = "macos"))]
pub fn read_memory_pressure_level() -> Metric<u32> {
    Metric::Unsupported
}

#[cfg(all(test, target_os = "macos"))]
mod tests {
    use super::*;

    #[test]
    fn live_host_statistics64_matches_total_and_satisfies_invariant() {
        let m = read_system_memory();
        let b = m
            .value()
            .expect("host_statistics64 should succeed on macOS");
        assert!(b.total_bytes >= 4 * 1024 * 1024 * 1024);
        assert!(b.used_bytes > 0);
        assert_eq!(b.used_bytes + b.available_bytes, b.total_bytes);
        assert!((0.0..=100.0).contains(&b.used_pct));
    }
}
