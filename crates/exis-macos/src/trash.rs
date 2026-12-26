use std::path::{Path, PathBuf};

/// Moves a validated file or directory to the macOS Trash via `NSFileManager.trashItemAtURL:resultingItemURL:error:`.
///
/// Official Apple Developer Documentation:
/// - `FileManager.trashItem(at:resultingItemURL:)`:
///   https://developer.apple.com/documentation/foundation/filemanager/1407693-trashitem
#[cfg(target_os = "macos")]
pub fn move_to_trash(path: &Path) -> Result<Option<PathBuf>, String> {
    use objc2::msg_send;
    use objc2::rc::{autoreleasepool, Retained};
    use objc2::runtime::{AnyClass, AnyObject, Bool};
    use objc2_foundation::NSString;

    let path_str = path
        .to_str()
        .ok_or_else(|| "Geçersiz UTF-8 dosya yolu.".to_string())?;
    if !path.is_absolute() {
        return Err("macOS Çöp Kutusu için tam dosya yolu zorunludur.".into());
    }

    autoreleasepool(|_| {
        let fm_cls = AnyClass::get(c"NSFileManager")
            .ok_or_else(|| "NSFileManager bulunamadı".to_string())?;
        let url_cls = AnyClass::get(c"NSURL").ok_or_else(|| "NSURL bulunamadı".to_string())?;

        let fm: Option<Retained<AnyObject>> = unsafe { msg_send![fm_cls, defaultManager] };
        let fm = fm.ok_or_else(|| "NSFileManager.defaultManager() boş döndü".to_string())?;

        let ns_path = NSString::from_str(path_str);
        let file_url: Option<Retained<AnyObject>> =
            unsafe { msg_send![url_cls, fileURLWithPath: &*ns_path] };
        let file_url = file_url.ok_or_else(|| "NSURL oluşturulamadı".to_string())?;

        let mut resulting_url: *mut AnyObject = std::ptr::null_mut();
        let mut ns_err: *mut AnyObject = std::ptr::null_mut();
        let ok: Bool = unsafe {
            msg_send![
                &*fm,
                trashItemAtURL: &*file_url,
                resultingItemURL: &mut resulting_url,
                error: &mut ns_err
            ]
        };

        if ok.as_bool() {
            let trashed_path = if !resulting_url.is_null() {
                let p_ns: Option<Retained<NSString>> = unsafe { msg_send![resulting_url, path] };
                p_ns.map(|s| PathBuf::from(s.to_string()))
            } else {
                None
            };
            Ok(trashed_path)
        } else {
            let err_msg = if !ns_err.is_null() {
                let desc: Option<Retained<NSString>> =
                    unsafe { msg_send![ns_err, localizedDescription] };
                desc.map(|s| s.to_string())
                    .unwrap_or_else(|| "NSFileManager.trashItemAtURL başarısız".into())
            } else {
                "NSFileManager.trashItemAtURL başarısız".into()
            };
            Err(err_msg)
        }
    })
}

#[cfg(not(target_os = "macos"))]
pub fn move_to_trash(_path: &Path) -> Result<Option<PathBuf>, String> {
    Err("macOS Çöp Kutusu yalnızca macOS üzerinde desteklenir.".into())
}

/// Reveals an existing validated path in macOS Finder (`open -R`).
#[cfg(target_os = "macos")]
pub fn reveal_in_finder(path: &Path) -> Result<(), String> {
    let raw = path
        .to_str()
        .ok_or_else(|| "Geçersiz UTF-8 dosya yolu.".to_string())?;
    let status = std::process::Command::new("/usr/bin/open")
        .args(["-R", raw])
        .status()
        .map_err(|e| format!("Finder açılamadı: {e}"))?;
    if status.success() {
        Ok(())
    } else {
        Err("Finder dosya konumunu açamadı.".into())
    }
}

#[cfg(not(target_os = "macos"))]
pub fn reveal_in_finder(_path: &Path) -> Result<(), String> {
    Err("Finder yalnızca macOS üzerinde desteklenir.".into())
}
