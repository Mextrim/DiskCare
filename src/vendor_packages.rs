use crate::disks;
use std::{
    fs::{self, File, OpenOptions},
    io::Write,
    mem::{self, size_of},
    path::{Path, PathBuf},
    ptr,
    sync::atomic::{AtomicBool, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};
use windows_sys::Win32::{
    Networking::WinHttp::*,
    Security::{Cryptography::*, WinTrust::*},
    UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
};

#[derive(Clone)]
pub struct Package {
    pub version: String,
    pub url: String,
    pub id: String,
    pub reinstall: bool,
}

pub fn valid_package(p: &Package) -> bool {
    let version = p.version.split('.').collect::<Vec<_>>();
    if version.len() != 2
        || version
            .iter()
            .any(|v| v.is_empty() || !v.bytes().all(|b| b.is_ascii_digit()))
        || p.id.is_empty()
        || !p.id.bytes().all(|b| b.is_ascii_digit())
    {
        return false;
    }
    let prefix = format!("https://us.download.nvidia.com/Windows/{}/", p.version);
    p.url.strip_prefix(&prefix).is_some_and(|name| {
        name.starts_with(&p.version)
            && name.ends_with(".exe")
            && name
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"-_.".contains(&b))
    })
}

struct HttpHandle(*mut std::ffi::c_void);
impl Drop for HttpHandle {
    fn drop(&mut self) {
        unsafe {
            WinHttpCloseHandle(self.0);
        }
    }
}
fn last_error() -> String {
    std::io::Error::last_os_error().to_string()
}

unsafe fn fetch(
    p: &Package,
    file: &mut File,
    cancel: &AtomicBool,
    progress: &mut impl FnMut(u64, Option<u64>),
) -> Result<(), String> {
    let path = p
        .url
        .strip_prefix("https://us.download.nvidia.com")
        .ok_or("Недопустимый адрес.")?;
    let session = WinHttpOpen(
        disks::wide(concat!("DiskCare/", env!("CARGO_PKG_VERSION"))).as_ptr(),
        WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
        ptr::null(),
        ptr::null(),
        0,
    );
    if session.is_null() {
        return Err(last_error());
    }
    let session = HttpHandle(session);
    WinHttpSetTimeouts(session.0, 15000, 15000, 30000, 60000);
    let conn = WinHttpConnect(
        session.0,
        disks::wide("us.download.nvidia.com").as_ptr(),
        443,
        0,
    );
    if conn.is_null() {
        return Err(last_error());
    }
    let conn = HttpHandle(conn);
    let req = WinHttpOpenRequest(
        conn.0,
        disks::wide("GET").as_ptr(),
        disks::wide(path).as_ptr(),
        ptr::null(),
        ptr::null(),
        ptr::null(),
        WINHTTP_FLAG_SECURE,
    );
    if req.is_null() {
        return Err(last_error());
    }
    let req = HttpHandle(req);
    let policy = WINHTTP_OPTION_REDIRECT_POLICY_NEVER;
    if WinHttpSetOption(
        req.0,
        WINHTTP_OPTION_REDIRECT_POLICY,
        &policy as *const _ as _,
        size_of::<u32>() as u32,
    ) == 0
        || WinHttpSendRequest(req.0, ptr::null(), 0, ptr::null(), 0, 0, 0) == 0
        || WinHttpReceiveResponse(req.0, ptr::null_mut()) == 0
    {
        return Err(last_error());
    }
    let mut status = 0u32;
    let mut size = size_of::<u32>() as u32;
    if WinHttpQueryHeaders(
        req.0,
        WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
        ptr::null(),
        &mut status as *mut _ as _,
        &mut size,
        ptr::null_mut(),
    ) == 0
        || status != 200
    {
        return Err(format!("Источник ответил HTTP {status}."));
    }
    let mut length = 0u32;
    size = size_of::<u32>() as u32;
    let total = if WinHttpQueryHeaders(
        req.0,
        WINHTTP_QUERY_CONTENT_LENGTH | WINHTTP_QUERY_FLAG_NUMBER,
        ptr::null(),
        &mut length as *mut _ as _,
        &mut size,
        ptr::null_mut(),
    ) != 0
    {
        Some(u64::from(length))
    } else {
        None
    };
    const LIMIT: u64 = 8 * 1024 * 1024 * 1024;
    if total.is_some_and(|n| n > LIMIT) {
        return Err("Пакет превышает допустимый размер.".into());
    }
    let mut buf = vec![0u8; 256 * 1024];
    let mut received = 0u64;
    loop {
        if cancel.load(Ordering::Relaxed) {
            return Err("Загрузка отменена.".into());
        }
        let mut n = 0u32;
        if WinHttpReadData(req.0, buf.as_mut_ptr() as _, buf.len() as u32, &mut n) == 0 {
            return Err(last_error());
        }
        if n == 0 {
            break;
        }
        received += u64::from(n);
        if received > LIMIT {
            return Err("Пакет превышает допустимый размер.".into());
        }
        file.write_all(&buf[..n as usize])
            .map_err(|e| e.to_string())?;
        progress(received, total);
    }
    if received == 0 || total.is_some_and(|n| n != received) {
        return Err("Загрузка не завершена.".into());
    }
    file.sync_all().map_err(|e| e.to_string())
}

pub fn verify(path: &Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    unsafe {
        let mut file: WINTRUST_FILE_INFO = mem::zeroed();
        file.cbStruct = size_of::<WINTRUST_FILE_INFO>() as u32;
        file.pcwszFilePath = wide.as_ptr();
        let mut data: WINTRUST_DATA = mem::zeroed();
        data.cbStruct = size_of::<WINTRUST_DATA>() as u32;
        data.dwUIChoice = WTD_UI_NONE;
        data.dwUnionChoice = WTD_CHOICE_FILE;
        data.Anonymous.pFile = &mut file;
        data.dwStateAction = WTD_STATEACTION_VERIFY;
        data.dwProvFlags = WTD_REVOCATION_CHECK_CHAIN_EXCLUDE_ROOT;
        let mut action = WINTRUST_ACTION_GENERIC_VERIFY_V2;
        let status = WinVerifyTrust(ptr::null_mut(), &mut action, &mut data as *mut _ as _);
        let mut publisher_ok = false;
        if status == 0 && !data.hWVTStateData.is_null() {
            let provider = WTHelperProvDataFromStateData(data.hWVTStateData);
            if !provider.is_null() {
                let signer = WTHelperGetProvSignerFromChain(provider, 0, 0, 0);
                if !signer.is_null()
                    && (*signer).csCertChain > 0
                    && !(*signer).pasCertChain.is_null()
                {
                    let cert = (*(*signer).pasCertChain).pCert;
                    if !cert.is_null() {
                        let mut name = [0u16; 256];
                        let len = CertGetNameStringW(
                            cert,
                            CERT_NAME_SIMPLE_DISPLAY_TYPE,
                            0,
                            ptr::null(),
                            name.as_mut_ptr(),
                            name.len() as u32,
                        );
                        if len > 1 && len as usize <= name.len() {
                            publisher_ok = String::from_utf16_lossy(&name[..len as usize - 1])
                                .eq_ignore_ascii_case("NVIDIA Corporation");
                        }
                    }
                }
            }
        }
        data.dwStateAction = WTD_STATEACTION_CLOSE;
        WinVerifyTrust(ptr::null_mut(), &mut action, &mut data as *mut _ as _);
        if status != 0 {
            return Err(format!(
                "Подпись не прошла проверку (0x{:08X}).",
                status as u32
            ));
        }
        if !publisher_ok {
            return Err("Издатель пакета не подтверждён как NVIDIA Corporation.".into());
        }
    }
    Ok(())
}

pub fn download(
    p: &Package,
    cancel: &AtomicBool,
    mut progress: impl FnMut(u64, Option<u64>),
) -> Result<PathBuf, String> {
    if !valid_package(p) {
        return Err("Недопустимый адрес пакета NVIDIA.".into());
    }
    let base = std::env::var_os("LOCALAPPDATA").ok_or("Не найдена папка LOCALAPPDATA.")?;
    let dir = PathBuf::from(base).join("DiskCare").join("Drivers");
    fs::create_dir_all(&dir).map_err(|e| e.to_string())?;
    let dest = dir.join(format!("NVIDIA-{}-{}.exe", p.version, p.id));
    if dest.exists() {
        verify(&dest)?;
        return Ok(dest);
    }
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos();
    let temp = dir.join(format!("NVIDIA-{}-{}.part.exe", std::process::id(), stamp));
    let mut file = OpenOptions::new()
        .write(true)
        .create_new(true)
        .open(&temp)
        .map_err(|e| e.to_string())?;
    let result = unsafe { fetch(p, &mut file, cancel, &mut progress) };
    drop(file);
    let result = result
        .and_then(|()| verify(&temp))
        .and_then(|()| fs::rename(&temp, &dest).map_err(|e| e.to_string()));
    if result.is_err() {
        let _ = fs::remove_file(&temp);
    }
    result.map(|()| dest)
}

pub fn launch(path: &Path) -> Result<(), String> {
    use std::os::windows::ffi::OsStrExt;
    verify(path)?;
    let wide: Vec<u16> = path.as_os_str().encode_wide().chain(Some(0)).collect();
    let result = unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            disks::wide("runas").as_ptr(),
            wide.as_ptr(),
            ptr::null(),
            ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    if result as isize <= 32 {
        Err("Не удалось запустить установщик NVIDIA.".into())
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Requires NVIDIA software installed and access to certificate services"]
    fn verifies_installed_nvidia_signature() {
        let path = Path::new(r"C:\Windows\System32\nvidia-smi.exe");
        verify(path).expect("NVIDIA signature verification failed");
    }
    #[test]
    fn accepts_only_official_package_urls() {
        let mut p = Package { version: "621.47".into(), id: "288950".into(), reinstall: false, url: "https://us.download.nvidia.com/Windows/621.47/621.47-desktop-win10-win11-64bit-international-dch-whql.exe".into() };
        assert!(valid_package(&p));
        p.url = "https://us.download.nvidia.com.evil.test/Windows/621.47/621.47.exe".into();
        assert!(!valid_package(&p));
        p.url = "https://us.download.nvidia.com/Windows/621.47/../evil.exe".into();
        assert!(!valid_package(&p));
    }
}
