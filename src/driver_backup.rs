use crate::disks;
use serde_json::json;
use std::{
    collections::HashMap,
    fs::{self, OpenOptions},
    io::{self, Read, Write},
    mem,
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
    ptr,
    sync::atomic::{AtomicBool, Ordering},
    time::{SystemTime, UNIX_EPOCH},
};
use windows_sys::Win32::{
    Devices::DeviceAndDriverInstallation::*,
    Foundation::{GetLastError, ERROR_NO_MORE_ITEMS, INVALID_HANDLE_VALUE},
    System::Registry::*,
};

const REPARSE: u32 = 0x400;

struct Devices(HDEVINFO);
impl Drop for Devices {
    fn drop(&mut self) {
        unsafe {
            SetupDiDestroyDeviceInfoList(self.0);
        }
    }
}

fn inf_name(s: &str) -> bool {
    let s = s.to_ascii_lowercase();
    s.strip_prefix("oem")
        .and_then(|v| v.strip_suffix(".inf"))
        .is_some_and(|v| !v.is_empty() && v.bytes().all(|b| b.is_ascii_digit()))
}

unsafe fn device_name(set: HDEVINFO, dev: &SP_DEVINFO_DATA) -> String {
    let mut buf = [0u16; 2048];
    if SetupDiGetDeviceRegistryPropertyW(
        set,
        dev,
        SPDRP_DEVICEDESC,
        ptr::null_mut(),
        buf.as_mut_ptr() as _,
        (buf.len() * 2) as u32,
        ptr::null_mut(),
    ) == 0
    {
        return "Неизвестное устройство".into();
    }
    let end = buf.iter().position(|v| *v == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}

unsafe fn installed_inf(set: HDEVINFO, dev: &SP_DEVINFO_DATA) -> Option<String> {
    let key = SetupDiOpenDevRegKey(set, dev, DICS_FLAG_GLOBAL, 0, DIREG_DRV, KEY_QUERY_VALUE);
    if key.is_null() || ptr::eq(key, INVALID_HANDLE_VALUE as HKEY) {
        return None;
    }
    let mut buf = [0u16; 512];
    let mut bytes = (buf.len() * 2) as u32;
    let code = RegQueryValueExW(
        key,
        disks::wide("InfPath").as_ptr(),
        ptr::null(),
        ptr::null_mut(),
        buf.as_mut_ptr() as _,
        &mut bytes,
    );
    RegCloseKey(key);
    if code != 0 {
        return None;
    }
    let end = buf.iter().position(|v| *v == 0).unwrap_or(buf.len());
    let name = String::from_utf16_lossy(&buf[..end]);
    inf_name(&name).then_some(name)
}

fn copy_tree(source: &Path, destination: &Path, cancel: &AtomicBool) -> Result<(), String> {
    let meta = fs::symlink_metadata(source).map_err(|e| e.to_string())?;
    if meta.file_attributes() & REPARSE != 0 {
        return Err("Ссылка пропущена.".into());
    }
    if cancel.load(Ordering::Relaxed) {
        return Err("Экспорт остановлен.".into());
    }
    if meta.is_dir() {
        fs::create_dir(destination).map_err(|e| e.to_string())?;
        for entry in fs::read_dir(source).map_err(|e| e.to_string())? {
            let entry = entry.map_err(|e| e.to_string())?;
            copy_tree(&entry.path(), &destination.join(entry.file_name()), cancel)?;
        }
    } else if meta.is_file() {
        let mut input = fs::File::open(source).map_err(|e| e.to_string())?;
        let mut output = OpenOptions::new()
            .write(true)
            .create_new(true)
            .open(destination)
            .map_err(|e| e.to_string())?;
        let mut buffer = vec![0u8; 256 * 1024];
        loop {
            if cancel.load(Ordering::Relaxed) {
                return Err("Экспорт остановлен.".into());
            }
            let count = input.read(&mut buffer).map_err(|e| e.to_string())?;
            if count == 0 {
                break;
            }
            output
                .write_all(&buffer[..count])
                .map_err(|e| e.to_string())?;
        }
    } else {
        return Err("Необычный тип файла пропущен.".into());
    }
    Ok(())
}

pub struct Report {
    pub path: PathBuf,
    pub packages: usize,
    pub skipped: usize,
    pub stopped: bool,
}

type DevicePackage = (String, String, PathBuf);
type Inventory = (Vec<DevicePackage>, usize);

fn inventory(cancel: &AtomicBool) -> Result<Inventory, String> {
    let root = PathBuf::from(std::env::var_os("SystemRoot").ok_or("SystemRoot не найден.")?)
        .join("System32")
        .join("DriverStore")
        .join("FileRepository")
        .canonicalize()
        .map_err(|e| e.to_string())?;
    let mut devices = Vec::new();
    let mut skipped = 0;
    unsafe {
        let raw = SetupDiGetClassDevsW(
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            DIGCF_PRESENT | DIGCF_ALLCLASSES,
        );
        if raw == INVALID_HANDLE_VALUE as HDEVINFO {
            return Err(io::Error::last_os_error().to_string());
        }
        let set = Devices(raw);
        for i in 0..10000 {
            if cancel.load(Ordering::Relaxed) {
                return Err("Экспорт остановлен.".into());
            }
            let mut dev: SP_DEVINFO_DATA = mem::zeroed();
            dev.cbSize = mem::size_of::<SP_DEVINFO_DATA>() as u32;
            if SetupDiEnumDeviceInfo(set.0, i, &mut dev) == 0 {
                if GetLastError() == ERROR_NO_MORE_ITEMS {
                    break;
                }
                return Err(io::Error::last_os_error().to_string());
            }
            let Some(inf) = installed_inf(set.0, &dev) else {
                skipped += 1;
                continue;
            };
            let mut path = vec![0u16; 32768];
            if SetupGetInfDriverStoreLocationW(
                disks::wide(&inf).as_ptr(),
                ptr::null(),
                ptr::null(),
                path.as_mut_ptr(),
                path.len() as u32,
                ptr::null_mut(),
            ) == 0
            {
                skipped += 1;
                continue;
            }
            let end = path.iter().position(|v| *v == 0).unwrap_or(path.len());
            let source = PathBuf::from(String::from_utf16_lossy(&path[..end]));
            let Ok(source) = source.canonicalize() else {
                skipped += 1;
                continue;
            };
            if !source
                .parent()
                .and_then(Path::parent)
                .is_some_and(|p| p == root)
            {
                skipped += 1;
                continue;
            }
            devices.push((device_name(set.0, &dev), inf, source));
        }
    }
    Ok((devices, skipped))
}

pub fn export(cancel: &AtomicBool, mut progress: impl FnMut(usize)) -> Result<Report, String> {
    let (devices, mut skipped) = inventory(cancel)?;
    let base = PathBuf::from(std::env::var_os("LOCALAPPDATA").ok_or("LOCALAPPDATA не найден.")?)
        .join("DiskCare")
        .join("DriverBackup");
    fs::create_dir_all(&base).map_err(|e| e.to_string())?;
    let stamp = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_nanos();
    let dest = base.join(format!("Backup-{stamp}"));
    fs::create_dir(&dest).map_err(|e| e.to_string())?;
    let mut copied: HashMap<PathBuf, Result<String, String>> = HashMap::new();
    let mut manifest = Vec::new();
    for (name, inf, source_inf) in devices {
        if cancel.load(Ordering::Relaxed) {
            skipped += 1;
            break;
        }
        let source = source_inf
            .parent()
            .ok_or("Некорректный путь INF.")?
            .to_owned();
        let index = copied.len();
        let folder = copied.entry(source.clone()).or_insert_with(|| {
            let label = format!("Package-{index:04}-{inf}");
            copy_tree(&source, &dest.join(&label), cancel).map(|()| label)
        });
        if folder.is_err() {
            skipped += 1;
        }
        manifest.push(
            json!({"device": name, "published_inf": inf, "folder": folder.as_ref().ok(), "error": folder.as_ref().err(),
            "store_inf": source_inf.file_name().map(|s| s.to_string_lossy().into_owned())}),
        );
        progress(copied.len());
    }
    let packages = copied.values().filter(|v| v.is_ok()).count();
    let data = serde_json::to_vec_pretty(&manifest).map_err(|e| e.to_string())?;
    fs::write(dest.join("devices.json"), data).map_err(|e| e.to_string())?;
    Ok(Report {
        path: dest,
        packages,
        skipped,
        stopped: cancel.load(Ordering::Relaxed),
    })
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn installed_packages_are_in_driver_store() {
        let (devices, _) = inventory(&AtomicBool::new(false)).unwrap();
        assert!(!devices.is_empty());
        assert!(devices
            .iter()
            .all(|(_, inf, path)| inf_name(inf) && path.is_file()));
    }
    #[test]
    fn accepts_only_published_oem_names() {
        assert!(inf_name("oem42.inf"));
        assert!(!inf_name("../oem42.inf"));
        assert!(!inf_name("display.inf"));
    }
    #[test]
    fn copies_fixture_without_overwriting() {
        let stamp = SystemTime::now()
            .duration_since(UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let base = std::env::temp_dir().join(format!("diskcare-backup-test-{stamp}"));
        fs::create_dir(&base).unwrap();
        let source = base.join("source");
        fs::create_dir(&source).unwrap();
        fs::write(source.join("test.inf"), b"fixture").unwrap();
        let dest = base.join("dest");
        let cancel = AtomicBool::new(false);
        copy_tree(&source, &dest, &cancel).unwrap();
        assert_eq!(fs::read(dest.join("test.inf")).unwrap(), b"fixture");
        assert!(copy_tree(&source, &dest, &cancel).is_err());
        fs::remove_dir_all(base).unwrap();
    }
}
