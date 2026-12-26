use exis_core::thermal::{FanReading, TempSensorReading, ThermalCapabilities};
use std::sync::{Mutex, OnceLock};
use std::time::{Duration, Instant};

#[derive(Clone, Debug)]
pub struct HardwareSnapshot {
    pub sensors: Vec<TempSensorReading>,
    pub fans: Vec<FanReading>,
    pub capabilities: ThermalCapabilities,
}

#[cfg(target_os = "macos")]
mod inner {
    use exis_core::thermal::{
        build_runtime_fan_readings, build_runtime_sensor_readings, classify_smc_temp_key,
        decode_smc_fan_rpm, decode_smc_temp, fourcc, DiscoveredTempSamples, FanReading,
        SmcTempBucket, TempSensorReading, ThermalCapabilities,
    };
    use std::ffi::{c_char, c_void, CStr};
    use std::process::Command;
    use std::ptr::null;
    use std::sync::{Mutex, OnceLock};
    use std::time::{Duration, Instant};

    #[repr(C)]
    struct CfOpaque {
        _private: [u8; 0],
    }

    #[link(name = "CoreFoundation", kind = "framework")]
    extern "C" {
        static kCFTypeDictionaryKeyCallBacks: CfOpaque;
        static kCFTypeDictionaryValueCallBacks: CfOpaque;

        fn CFStringCreateWithCString(
            alloc: *const c_void,
            c_str: *const c_char,
            encoding: u32,
        ) -> *const c_void;
        fn CFStringGetCString(
            the_string: *const c_void,
            buffer: *mut c_char,
            buffer_size: isize,
            encoding: u32,
        ) -> bool;
        fn CFNumberCreate(
            alloc: *const c_void,
            the_type: isize,
            value_ptr: *const c_void,
        ) -> *const c_void;
        fn CFDictionaryCreate(
            alloc: *const c_void,
            keys: *const *const c_void,
            values: *const *const c_void,
            num_values: isize,
            key_callbacks: *const c_void,
            value_callbacks: *const c_void,
        ) -> *const c_void;
        fn CFArrayGetCount(the_array: *const c_void) -> isize;
        fn CFArrayGetValueAtIndex(the_array: *const c_void, idx: isize) -> *const c_void;
        fn CFRelease(cf: *const c_void);
    }

    #[link(name = "IOKit", kind = "framework")]
    extern "C" {
        fn IOHIDEventSystemClientCreate(allocator: *const c_void) -> *const c_void;
        fn IOHIDEventSystemClientSetMatching(client: *const c_void, matching: *const c_void);
        fn IOHIDEventSystemClientCopyServices(client: *const c_void) -> *const c_void;
        fn IOHIDServiceClientCopyProperty(
            service: *const c_void,
            key: *const c_void,
        ) -> *const c_void;
        fn IOHIDServiceClientCopyEvent(
            service: *const c_void,
            event_type: i64,
            options: i32,
            timestamp: i64,
        ) -> *const c_void;
        fn IOHIDEventGetFloatValue(event: *const c_void, field: u32) -> f64;

        fn IOServiceMatching(name: *const c_char) -> *const c_void;
        fn IOServiceGetMatchingService(main_port: u32, matching: *const c_void) -> u32;
        fn IOServiceOpen(service: u32, owning_task: u32, conn_type: u32, connect: *mut u32) -> i32;
        fn IOServiceClose(connect: u32) -> i32;
        fn IOObjectRelease(object: u32) -> i32;
        fn IOConnectCallStructMethod(
            connection: u32,
            selector: u32,
            input_struct: *const c_void,
            input_size: usize,
            output_struct: *mut c_void,
            output_size: *mut usize,
        ) -> i32;
    }

    extern "C" {
        static mach_task_self_: u32;
    }

    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    struct SmcVers {
        major: u8,
        minor: u8,
        build: u8,
        reserved: u8,
        release: u16,
    }

    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    struct SmcPLimitData {
        version: u16,
        length: u16,
        cpu_plimit: u32,
        gpu_plimit: u32,
        mem_plimit: u32,
    }

    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    struct SmcKeyInfo {
        data_size: u32,
        data_type: u32,
        data_attributes: u8,
    }

    #[repr(C)]
    #[derive(Default, Clone, Copy)]
    struct SmcKeyData {
        key: u32,
        vers: SmcVers,
        p_limit_data: SmcPLimitData,
        key_info: SmcKeyInfo,
        result: u8,
        status: u8,
        data8: u8,
        _pad: u8,
        data32: u32,
        bytes: [u8; 32],
    }

    fn open_smc() -> Option<u32> {
        unsafe {
            let matching = IOServiceMatching(c"AppleSMC".as_ptr());
            if matching.is_null() {
                return None;
            }
            let service = IOServiceGetMatchingService(0, matching);
            if service == 0 {
                return None;
            }
            let mut conn: u32 = 0;
            let res = IOServiceOpen(service, mach_task_self_, 0, &mut conn);
            IOObjectRelease(service);
            if res == 0 {
                Some(conn)
            } else {
                None
            }
        }
    }

    unsafe fn smc_read_with_size(conn: u32, key: &[u8; 4], data_size: u32) -> Option<[u8; 32]> {
        let mut input = SmcKeyData::default();
        let mut output = SmcKeyData::default();
        let size = std::mem::size_of::<SmcKeyData>();
        let mut out_size = size;

        input.key = fourcc(key);
        input.key_info.data_size = data_size;
        input.data8 = 5; // kSMCReadKey
        if IOConnectCallStructMethod(
            conn,
            2,
            &input as *const _ as *const c_void,
            size,
            &mut output as *mut _ as *mut c_void,
            &mut out_size,
        ) != 0
            || output.result != 0
        {
            return None;
        }
        Some(output.bytes)
    }

    unsafe fn smc_read(conn: u32, key: &[u8; 4]) -> Option<([u8; 32], u32, u32)> {
        let mut input = SmcKeyData::default();
        let mut output = SmcKeyData::default();
        let size = std::mem::size_of::<SmcKeyData>();
        let mut out_size = size;

        input.key = fourcc(key);
        input.data8 = 9; // kSMCGetKeyInfo
        if IOConnectCallStructMethod(
            conn,
            2,
            &input as *const _ as *const c_void,
            size,
            &mut output as *mut _ as *mut c_void,
            &mut out_size,
        ) != 0
            || output.result != 0
        {
            return None;
        }
        let data_size = output.key_info.data_size;
        let data_type = output.key_info.data_type;

        let bytes = smc_read_with_size(conn, key, data_size)?;
        Some((bytes, data_size, data_type))
    }

    unsafe fn smc_key_at_index(conn: u32, index: u32) -> Option<[u8; 4]> {
        let mut input = SmcKeyData::default();
        let mut output = SmcKeyData::default();
        let size = std::mem::size_of::<SmcKeyData>();
        let mut out_size = size;
        input.data8 = 8; // kSMCGetKeyFromIndex
        input.data32 = index;
        if IOConnectCallStructMethod(
            conn,
            2,
            &input as *const _ as *const c_void,
            size,
            &mut output as *mut _ as *mut c_void,
            &mut out_size,
        ) == 0
            && output.result == 0
        {
            Some(output.key.to_be_bytes())
        } else {
            None
        }
    }

    fn ssd_display_name() -> &'static str {
        static SSD_NAME: OnceLock<String> = OnceLock::new();
        SSD_NAME.get_or_init(|| {
            if let Ok(out) = Command::new("/usr/sbin/diskutil")
                .args(["info", "disk0"])
                .output()
            {
                let s = String::from_utf8_lossy(&out.stdout);
                for line in s.lines() {
                    if line.contains("Device / Media Name:") {
                        if let Some(name) = line.split(':').nth(1) {
                            let clean = name.trim();
                            if !clean.is_empty() {
                                return clean.to_string();
                            }
                        }
                    }
                }
            }
            "APPLE SSD".to_string()
        })
    }

    #[derive(Clone, Copy)]
    struct CachedSmcTempKey {
        key: [u8; 4],
        data_size: u32,
        data_type: u32,
        bucket: SmcTempBucket,
    }

    fn cached_smc_temp_keys() -> &'static Vec<CachedSmcTempKey> {
        static KEYS: OnceLock<Vec<CachedSmcTempKey>> = OnceLock::new();
        KEYS.get_or_init(|| {
            let mut found = Vec::new();
            let Some(conn) = open_smc() else {
                return found;
            };
            unsafe {
                let total = smc_read(conn, b"#KEY")
                    .map(|(b, _, _)| u32::from_be_bytes([b[0], b[1], b[2], b[3]]))
                    .unwrap_or(0)
                    .min(4096);
                for idx in 0..total {
                    if let Some(k) = smc_key_at_index(conn, idx) {
                        if let Some(bucket) = classify_smc_temp_key(&k) {
                            if let Some((b, s, t)) = smc_read(conn, &k) {
                                if decode_smc_temp(&b, s, t).is_some() {
                                    found.push(CachedSmcTempKey {
                                        key: k,
                                        data_size: s,
                                        data_type: t,
                                        bucket,
                                    });
                                }
                            }
                        }
                    }
                }
                IOServiceClose(conn);
            }
            found.sort_by_key(|entry| entry.key);
            found
        })
    }

    type HidCacheEntry = (Instant, Option<f64>, Option<f64>);

    fn read_hid_die_and_nand_cached(ttl: Duration) -> (Option<f64>, Option<f64>) {
        static HID_CACHE: OnceLock<Mutex<Option<HidCacheEntry>>> = OnceLock::new();
        let cache = HID_CACHE.get_or_init(|| Mutex::new(None));
        {
            let guard = cache.lock().unwrap_or_else(|e| e.into_inner());
            if let Some((ts, pmu, nand)) = *guard {
                if ts.elapsed() < ttl {
                    return (pmu, nand);
                }
            }
        }
        let (pmu, nand) = read_hid_die_and_nand();
        *cache.lock().unwrap_or_else(|e| e.into_inner()) = Some((Instant::now(), pmu, nand));
        (pmu, nand)
    }

    fn read_hid_die_and_nand() -> (Option<f64>, Option<f64>) {
        const K_CF_STRING_ENCODING_UTF8: u32 = 0x0800_0100;
        const K_CF_NUMBER_SINT32_TYPE: isize = 3;
        const K_IOHID_EVENT_TYPE_TEMPERATURE: i64 = 15;

        let mut pmu_dies = Vec::new();
        let mut nand_temps = Vec::new();

        unsafe {
            let make_cf =
                |s: &CStr| CFStringCreateWithCString(null(), s.as_ptr(), K_CF_STRING_ENCODING_UTF8);
            let client = IOHIDEventSystemClientCreate(null());
            if client.is_null() {
                return (None, None);
            }
            let k_page = make_cf(c"PrimaryUsagePage");
            let k_usage = make_cf(c"PrimaryUsage");
            let page_val: i32 = 0xff00;
            let usage_val: i32 = 5;
            let v_page = CFNumberCreate(
                null(),
                K_CF_NUMBER_SINT32_TYPE,
                &page_val as *const _ as *const c_void,
            );
            let v_usage = CFNumberCreate(
                null(),
                K_CF_NUMBER_SINT32_TYPE,
                &usage_val as *const _ as *const c_void,
            );
            let dict = if !k_page.is_null()
                && !k_usage.is_null()
                && !v_page.is_null()
                && !v_usage.is_null()
            {
                let keys = [k_page, k_usage];
                let vals = [v_page, v_usage];
                CFDictionaryCreate(
                    null(),
                    keys.as_ptr(),
                    vals.as_ptr(),
                    2,
                    &kCFTypeDictionaryKeyCallBacks as *const CfOpaque as *const c_void,
                    &kCFTypeDictionaryValueCallBacks as *const CfOpaque as *const c_void,
                )
            } else {
                null()
            };
            if !dict.is_null() {
                IOHIDEventSystemClientSetMatching(client, dict);
                let services = IOHIDEventSystemClientCopyServices(client);
                if !services.is_null() {
                    let prod_key = make_cf(c"Product");
                    if !prod_key.is_null() {
                        let count = CFArrayGetCount(services);
                        for i in 0..count {
                            let svc = CFArrayGetValueAtIndex(services, i);
                            if svc.is_null() {
                                continue;
                            }
                            let event = IOHIDServiceClientCopyEvent(
                                svc,
                                K_IOHID_EVENT_TYPE_TEMPERATURE,
                                0,
                                0,
                            );
                            if event.is_null() {
                                continue;
                            }
                            let temp = IOHIDEventGetFloatValue(
                                event,
                                (K_IOHID_EVENT_TYPE_TEMPERATURE as u32) << 16,
                            );
                            CFRelease(event);
                            if !temp.is_finite() || !(12.0..=115.0).contains(&temp) {
                                continue;
                            }
                            let name_ref = IOHIDServiceClientCopyProperty(svc, prod_key);
                            if !name_ref.is_null() {
                                let mut buf = [0i8; 256];
                                if CFStringGetCString(
                                    name_ref,
                                    buf.as_mut_ptr(),
                                    buf.len() as isize,
                                    K_CF_STRING_ENCODING_UTF8,
                                ) {
                                    let name = CStr::from_ptr(buf.as_ptr())
                                        .to_string_lossy()
                                        .to_lowercase();
                                    if name.contains("tcal") {
                                        // Skip calibration constants
                                    } else if name.contains("nand") {
                                        nand_temps.push(temp);
                                    } else if name.contains("tdie") {
                                        pmu_dies.push(temp);
                                    }
                                }
                                CFRelease(name_ref);
                            }
                        }
                        CFRelease(prod_key);
                    }
                    CFRelease(services);
                }
                CFRelease(dict);
            }
            if !v_usage.is_null() {
                CFRelease(v_usage);
            }
            if !v_page.is_null() {
                CFRelease(v_page);
            }
            if !k_usage.is_null() {
                CFRelease(k_usage);
            }
            if !k_page.is_null() {
                CFRelease(k_page);
            }
            CFRelease(client);
        }

        let avg = |v: &[f64]| {
            if v.is_empty() {
                None
            } else {
                Some(((v.iter().sum::<f64>() / v.len() as f64) * 10.0).round() / 10.0)
            }
        };
        (avg(&pmu_dies), avg(&nand_temps))
    }

    fn hardware_core_limits() -> (Option<usize>, Option<usize>) {
        static LIMITS: OnceLock<(Option<usize>, Option<usize>)> = OnceLock::new();
        *LIMITS.get_or_init(|| {
            let p = crate::vm_stats::read_sysctl_u32(c"hw.perflevel0.physicalcpu")
                .map(|v| v as usize)
                .filter(|&v| v > 0);
            let e = crate::vm_stats::read_sysctl_u32(c"hw.perflevel1.physicalcpu")
                .map(|v| v as usize)
                .filter(|&v| v > 0);
            (p, e)
        })
    }

    pub fn read_temp_sensors() -> Vec<TempSensorReading> {
        let (max_perf, max_eff) = hardware_core_limits();
        let mut samples = DiscoveredTempSamples {
            ssd_label: ssd_display_name().to_string(),
            max_eff_cores: max_eff,
            max_perf_cores: max_perf,
            ..Default::default()
        };

        if let Some(conn) = open_smc() {
            unsafe {
                for entry in cached_smc_temp_keys() {
                    let Some(bytes) = smc_read_with_size(conn, &entry.key, entry.data_size) else {
                        continue;
                    };
                    let Some(temp) = decode_smc_temp(&bytes, entry.data_size, entry.data_type)
                    else {
                        continue;
                    };
                    match entry.bucket {
                        SmcTempBucket::Airport => samples.airport = Some(temp),
                        SmcTempBucket::MemProx => samples.mem_prox = Some(temp),
                        SmcTempBucket::Ssd => samples.ssd_temps.push(temp),
                        SmcTempBucket::EffCore => samples.eff_cores.push(temp),
                        SmcTempBucket::PerfCore => samples.perf_cores.push(temp),
                        SmcTempBucket::GpuCluster => samples.gpu_clusters.push(temp),
                        SmcTempBucket::Pmu => samples.pmu_temps.push(temp),
                    }
                }
                IOServiceClose(conn);
            }
        }

        let need_cpu_hid = samples.eff_cores.is_empty() && samples.perf_cores.is_empty();
        let need_ssd_or_pmu_hid = samples.ssd_temps.is_empty() || samples.pmu_temps.is_empty();
        let (hid_pmu_avg, hid_nand_avg) = if need_cpu_hid {
            read_hid_die_and_nand()
        } else if need_ssd_or_pmu_hid {
            read_hid_die_and_nand_cached(Duration::from_secs(5))
        } else {
            (None, None)
        };
        samples.hid_pmu_avg = hid_pmu_avg;
        samples.hid_nand_avg = hid_nand_avg;

        build_runtime_sensor_readings(&samples)
    }

    pub fn read_fans() -> (Vec<FanReading>, ThermalCapabilities) {
        let Some(conn) = open_smc() else {
            return build_runtime_fan_readings(&[]);
        };
        let mut raw = Vec::new();
        unsafe {
            let count = smc_read(conn, b"FNum")
                .map(|(b, _, _)| b[0] as usize)
                .unwrap_or(0)
                .min(4);
            for idx in 0..count {
                let d = b'0' + idx as u8;
                let cur = smc_read(conn, &[b'F', d, b'A', b'c'])
                    .and_then(|(b, s, t)| decode_smc_fan_rpm(&b, s, t));
                let min = smc_read(conn, &[b'F', d, b'M', b'n'])
                    .and_then(|(b, s, t)| decode_smc_fan_rpm(&b, s, t));
                let max = smc_read(conn, &[b'F', d, b'M', b'x'])
                    .and_then(|(b, s, t)| decode_smc_fan_rpm(&b, s, t));
                raw.push((cur, min, max));
            }
            IOServiceClose(conn);
        }
        build_runtime_fan_readings(&raw)
    }
}

#[cfg(not(target_os = "macos"))]
mod inner {
    use exis_core::thermal::{FanReading, TempSensorReading, ThermalCapabilities};
    pub fn read_temp_sensors() -> Vec<TempSensorReading> {
        Vec::new()
    }
    pub fn read_fans() -> (Vec<FanReading>, ThermalCapabilities) {
        (
            Vec::new(),
            ThermalCapabilities {
                has_fans: false,
                fan_count: 0,
                sensor_count: 0,
                passive_cooling: true,
            },
        )
    }
}

pub fn read_temp_sensors() -> Vec<TempSensorReading> {
    inner::read_temp_sensors()
}

pub fn read_fans() -> (Vec<FanReading>, ThermalCapabilities) {
    inner::read_fans()
}

type HwCacheEntry = (Instant, HardwareSnapshot);
static HW_CACHE: OnceLock<Mutex<Option<HwCacheEntry>>> = OnceLock::new();

pub fn refresh_and_cache_hw() -> HardwareSnapshot {
    let sensors = read_temp_sensors();
    let (fans, mut capabilities) = read_fans();
    capabilities.sensor_count = sensors.len();
    let snap = HardwareSnapshot {
        sensors,
        fans,
        capabilities,
    };
    let cache = HW_CACHE.get_or_init(|| Mutex::new(None));
    *cache.lock().unwrap_or_else(|e| e.into_inner()) = Some((Instant::now(), snap.clone()));
    snap
}

pub fn read_cached_hw_or_live(max_age: Duration) -> HardwareSnapshot {
    let cache = HW_CACHE.get_or_init(|| Mutex::new(None));
    {
        let guard = cache.lock().unwrap_or_else(|e| e.into_inner());
        if let Some((ts, ref snap)) = *guard {
            if ts.elapsed() < max_age {
                return snap.clone();
            }
        }
    }
    refresh_and_cache_hw()
}
