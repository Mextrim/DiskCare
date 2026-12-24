use crate::disks::Drive;
use std::{
    env, fs,
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, SystemTime},
};

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Kind {
    Temp,
    Nvidia,
    Emulator,
    Adobe,
    Other,
}
impl Kind {
    pub fn label(self) -> &'static str {
        match self {
            Self::Temp => "Временные файлы",
            Self::Nvidia => "NVIDIA",
            Self::Emulator => "Кэш эмуляторов коробочки эсс и икс",
            Self::Adobe => "Кэш Adobe",
            Self::Other => "Старые файлы на других дисках",
        }
    }
}
#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Options {
    pub temp: bool,
    pub nvidia: bool,
    pub emulator: bool,
    pub adobe: bool,
    pub other: bool,
}
impl Default for Options {
    fn default() -> Self {
        Self {
            temp: true,
            nvidia: true,
            emulator: false,
            adobe: false,
            other: false,
        }
    }
}
#[derive(Clone)]
pub struct Item {
    pub path: PathBuf,
    pub size: u64,
    pub kind: Kind,
    base: PathBuf,
    modified: u64,
}
#[derive(Default)]
pub struct Scan {
    pub items: Vec<Item>,
    pub skipped: u64,
    pub limited: bool,
    pub stopped: bool,
    pub adobe_busy: bool,
}
const LIMIT: usize = 10000;
fn plain(m: &fs::Metadata) -> bool {
    m.file_attributes() & (0x2 | 0x4 | 0x400) == 0
}
fn ext(path: &Path) -> bool {
    path.extension()
        .and_then(|s| s.to_str())
        .map(|s| {
            matches!(
                s.to_ascii_lowercase().as_str(),
                "tmp" | "temp" | "log" | "dmp"
            )
        })
        .unwrap_or(false)
}
fn excluded(name: &str) -> bool {
    let s = name.to_ascii_lowercase();
    s.starts_with('$')
        || matches!(
            s.as_str(),
            "windows"
                | "program files"
                | "program files (x86)"
                | "programdata"
                | "users"
                | "system volume information"
                | "recovery"
                | "windowsapps"
                | "wpsystem"
                | "perflogs"
        )
}
fn c_root(var: &str, suffix: &str) -> Option<PathBuf> {
    let p = PathBuf::from(env::var_os(var)?);
    if !p.starts_with("C:\\") {
        return None;
    }
    Some(p.join(suffix))
}
fn adobe_running() -> bool {
    use windows_sys::Win32::{
        Foundation::{CloseHandle, INVALID_HANDLE_VALUE},
        System::Diagnostics::ToolHelp::{
            CreateToolhelp32Snapshot, Process32FirstW, Process32NextW, PROCESSENTRY32W,
            TH32CS_SNAPPROCESS,
        },
    };
    unsafe {
        let snapshot = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snapshot == INVALID_HANDLE_VALUE {
            return true;
        }
        let mut entry: PROCESSENTRY32W = std::mem::zeroed();
        entry.dwSize = std::mem::size_of::<PROCESSENTRY32W>() as u32;
        let mut found = false;
        let mut ok = Process32FirstW(snapshot, &mut entry);
        if ok == 0 {
            CloseHandle(snapshot);
            return true;
        }
        while ok != 0 {
            let end = entry
                .szExeFile
                .iter()
                .position(|&v| v == 0)
                .unwrap_or(entry.szExeFile.len());
            let name = String::from_utf16_lossy(&entry.szExeFile[..end]).to_ascii_lowercase();
            if matches!(
                name.as_str(),
                "afterfx.exe"
                    | "aerender.exe"
                    | "photoshop.exe"
                    | "lightroom.exe"
                    | "lightroomclassic.exe"
                    | "adobe bridge.exe"
                    | "bridge.exe"
                    | "adobe media encoder.exe"
                    | "adobe premiere pro.exe"
                    | "dynamiclinkmanager.exe"
            ) {
                found = true;
                break;
            }
            ok = Process32NextW(snapshot, &mut entry);
        }
        CloseHandle(snapshot);
        found
    }
}
fn no_reparse_ancestors(path: &Path) -> bool {
    path.ancestors().all(|p| {
        fs::symlink_metadata(p)
            .map(|m| m.file_attributes() & 0x400 == 0)
            .unwrap_or(false)
    })
}
fn adobe_roots() -> Vec<(PathBuf, Kind)> {
    let mut roots = Vec::new();
    if let Some(appdata) = env::var_os("APPDATA") {
        let common = PathBuf::from(appdata).join("Adobe/Common");
        for folder in ["Media Cache Files", "Peak Files"] {
            roots.push((common.join(folder), Kind::Adobe));
        }
    }
    if let Some(local) = env::var_os("LOCALAPPDATA") {
        let local = PathBuf::from(local);
        roots.push((local.join("Adobe/CameraRaw/Cache"), Kind::Adobe));
        let ae = local.join("Temp/Adobe/After Effects");
        if no_reparse_ancestors(&ae) {
            if let Ok(versions) = fs::read_dir(ae) {
                for version in versions.flatten() {
                    let name = version.file_name().to_string_lossy().into_owned();
                    if !name.chars().all(|c| c.is_ascii_digit() || c == '.')
                        || name.is_empty()
                        || !no_reparse_ancestors(&version.path())
                    {
                        continue;
                    }
                    if let Ok(entries) = fs::read_dir(version.path()) {
                        for entry in entries.flatten() {
                            let name = entry.file_name().to_string_lossy().to_ascii_lowercase();
                            if name.starts_with("disk cache - ") && name.ends_with(".noindex") {
                                roots.push((entry.path(), Kind::Adobe));
                            }
                        }
                    }
                }
            }
        }
    }
    roots
}
fn adobe_cache_file(path: &Path) -> bool {
    let extension = path
        .extension()
        .and_then(|s| s.to_str())
        .unwrap_or("")
        .to_ascii_lowercase();
    // Restrict formats to their corresponding cache directories.
    let parts: Vec<_> = path
        .components()
        .filter_map(|p| p.as_os_str().to_str())
        .map(str::to_ascii_lowercase)
        .collect();
    let has = |s: &str| parts.iter().any(|p| p == s);
    match extension.as_str() {
        "cfa" | "pek" | "ims" => has("media cache files") || has("peak files"),
        "dat" => has("cameraraw") && has("cache"),
        "aecache" => parts
            .iter()
            .any(|p| p.starts_with("disk cache - ") && p.ends_with(".noindex")),
        _ => false,
    }
}
fn eligible(kind: Kind, path: &Path, meta: &fs::Metadata, cutoff: SystemTime) -> bool {
    match kind {
        Kind::Temp => {
            matches!((meta.created(), meta.modified()), (Ok(c), Ok(m)) if c < cutoff && m < cutoff)
        }
        Kind::Nvidia => path
            .extension()
            .and_then(|s| s.to_str())
            .map(|s| s.eq_ignore_ascii_case("nvph"))
            .unwrap_or(false),
        Kind::Emulator => true,
        Kind::Adobe => adobe_cache_file(path),
        Kind::Other => ext(path) && meta.modified().map(|m| m < cutoff).unwrap_or(false),
    }
}

pub fn scan(options: Options, drives: &[Drive], cancel: &AtomicBool) -> Scan {
    let mut result = Scan::default();
    let mut roots = Vec::new();
    if options.temp {
        if let Some(p) = c_root("LOCALAPPDATA", "Temp") {
            roots.push((p, Kind::Temp));
        }
    }
    if options.nvidia {
        if let Some(p) = c_root("LOCALAPPDATA", "NVIDIA\\DXCache") {
            roots.push((p, Kind::Nvidia));
        }
    }
    if options.emulator {
        if let Some(p) = c_root("APPDATA", "app.skuza.vodka\\cache") {
            roots.push((p, Kind::Emulator));
        }
    }
    if options.adobe {
        if adobe_running() {
            result.adobe_busy = true;
        } else {
            roots.extend(adobe_roots());
        }
    }
    if options.other {
        for d in drives.iter().filter(|d| d.letter != 'C') {
            roots.push((d.root(), Kind::Other));
        }
    }
    for (base, kind) in roots {
        if !no_reparse_ancestors(&base) {
            continue;
        }
        let days = if kind == Kind::Other { 30 } else { 7 };
        let cutoff = SystemTime::now()
            .checked_sub(Duration::from_secs(days * 86400))
            .unwrap_or(SystemTime::UNIX_EPOCH);
        let mut dirs = vec![base.clone()];
        while let Some(dir) = dirs.pop() {
            if cancel.load(Ordering::Relaxed) {
                result.stopped = true;
                return result;
            }
            match fs::symlink_metadata(&dir) {
                Ok(m) if m.is_dir() && plain(&m) => {}
                Err(e) if e.kind() == std::io::ErrorKind::NotFound => continue,
                _ => {
                    result.skipped += 1;
                    continue;
                }
            }
            let Ok(entries) = fs::read_dir(&dir) else {
                result.skipped += 1;
                continue;
            };
            for entry in entries {
                if cancel.load(Ordering::Relaxed) {
                    result.stopped = true;
                    return result;
                }
                let Ok(entry) = entry else {
                    result.skipped += 1;
                    continue;
                };
                let path = entry.path();
                if kind == Kind::Temp
                    && dir == base
                    && path
                        .file_name()
                        .and_then(|s| s.to_str())
                        .is_some_and(|s| s.eq_ignore_ascii_case("Adobe"))
                {
                    continue;
                }
                if kind == Kind::Other
                    && dir == base
                    && path
                        .file_name()
                        .and_then(|s| s.to_str())
                        .map(excluded)
                        .unwrap_or(true)
                {
                    continue;
                }
                let Ok(meta) = fs::symlink_metadata(&path) else {
                    result.skipped += 1;
                    continue;
                };
                if !plain(&meta) {
                    continue;
                }
                if meta.is_dir() {
                    dirs.push(path);
                    continue;
                }
                if !meta.is_file() || !eligible(kind, &path, &meta, cutoff) {
                    continue;
                }
                let modified = meta.last_write_time();
                result.items.push(Item {
                    path,
                    size: meta.len(),
                    kind,
                    base: base.clone(),
                    modified,
                });
                if result.items.len() >= LIMIT {
                    result.limited = true;
                    result
                        .items
                        .sort_by_key(|item| std::cmp::Reverse(item.size));
                    return result;
                }
            }
        }
    }
    result
        .items
        .sort_by_key(|item| std::cmp::Reverse(item.size));
    result
}

fn still_valid(item: &Item) -> bool {
    if !no_reparse_ancestors(&item.base)
        || (item.kind == Kind::Adobe && !adobe_cache_file(&item.path))
    {
        return false;
    }
    let Ok(relative) = item.path.strip_prefix(&item.base) else {
        return false;
    };
    let Ok(base) = fs::symlink_metadata(&item.base) else {
        return false;
    };
    if !base.is_dir() || !plain(&base) {
        return false;
    }
    let mut current = item.base.clone();
    for (i, part) in relative.components().enumerate() {
        let std::path::Component::Normal(part) = part else {
            return false;
        };
        if i == 0 && item.kind == Kind::Other && part.to_str().map(excluded).unwrap_or(true) {
            return false;
        }
        current.push(part);
        let Ok(m) = fs::symlink_metadata(&current) else {
            return false;
        };
        if !plain(&m) {
            return false;
        }
    }
    let Ok(m) = fs::symlink_metadata(&item.path) else {
        return false;
    };
    m.is_file() && m.len() == item.size && m.last_write_time() == item.modified
}

// Delete through the verified handle so a replaced path cannot redirect deletion.
fn delete_valid(item: &Item) -> bool {
    use crate::disks;
    use std::{ffi::OsString, ptr};
    use windows_sys::Win32::{
        Foundation::{CloseHandle, INVALID_HANDLE_VALUE},
        Storage::FileSystem::*,
    };
    if !still_valid(item) {
        return false;
    }
    unsafe {
        let name = disks::wide(item.path.as_os_str());
        let handle = CreateFileW(
            name.as_ptr(),
            DELETE | FILE_READ_ATTRIBUTES,
            FILE_SHARE_READ | FILE_SHARE_WRITE,
            ptr::null(),
            OPEN_EXISTING,
            FILE_FLAG_OPEN_REPARSE_POINT,
            ptr::null_mut(),
        );
        if handle == INVALID_HANDLE_VALUE {
            return false;
        }
        struct Guard(windows_sys::Win32::Foundation::HANDLE);
        impl Drop for Guard {
            fn drop(&mut self) {
                unsafe {
                    CloseHandle(self.0);
                }
            }
        }
        let _guard = Guard(handle);
        let mut info: BY_HANDLE_FILE_INFORMATION = std::mem::zeroed();
        if GetFileInformationByHandle(handle, &mut info) == 0
            || info.dwFileAttributes
                & (FILE_ATTRIBUTE_DIRECTORY
                    | FILE_ATTRIBUTE_REPARSE_POINT
                    | FILE_ATTRIBUTE_HIDDEN
                    | FILE_ATTRIBUTE_SYSTEM)
                != 0
            || info.nNumberOfLinks != 1
            || ((u64::from(info.nFileSizeHigh) << 32) | u64::from(info.nFileSizeLow)) != item.size
            || ((u64::from(info.ftLastWriteTime.dwHighDateTime) << 32)
                | u64::from(info.ftLastWriteTime.dwLowDateTime))
                != item.modified
        {
            return false;
        }
        let mut final_path = vec![0u16; 32768];
        let n = GetFinalPathNameByHandleW(
            handle,
            final_path.as_mut_ptr(),
            final_path.len() as u32,
            FILE_NAME_NORMALIZED | VOLUME_NAME_DOS,
        ) as usize;
        if n == 0 || n >= final_path.len() {
            return false;
        }
        let mut expected = OsString::from(r"\\?\");
        expected.push(item.path.as_os_str());
        let expected = disks::wide(expected);
        let fold = |c: u16| if (65..=90).contains(&c) { c + 32 } else { c };
        if n + 1 != expected.len()
            || !final_path[..n]
                .iter()
                .copied()
                .map(fold)
                .eq(expected[..n].iter().copied().map(fold))
        {
            return false;
        }
        let disposition = FILE_DISPOSITION_INFO { DeleteFile: 1 };
        SetFileInformationByHandle(
            handle,
            FileDispositionInfo,
            &disposition as *const _ as _,
            std::mem::size_of_val(&disposition) as u32,
        ) != 0
    }
}

pub fn delete(items: Vec<Item>, mut progress: impl FnMut(usize)) -> (usize, u64, usize) {
    let mut count = 0;
    let mut bytes = 0;
    let mut skipped = 0;
    let mut adobe_checks = 0usize;
    let mut adobe_busy = false;
    for (i, item) in items.iter().enumerate() {
        if item.kind == Kind::Adobe {
            if adobe_checks.is_multiple_of(100) {
                adobe_busy = adobe_running();
            }
            adobe_checks += 1;
        }
        if !(item.kind == Kind::Adobe && adobe_busy) && delete_valid(item) {
            count += 1;
            bytes += item.size;
        } else {
            skipped += 1;
        }
        if i % 100 == 0 {
            progress(i + 1);
        }
    }
    (count, bytes, skipped)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn filters_are_conservative() {
        assert!(excluded("Windows"));
        assert!(excluded("$Recycle.Bin"));
        assert!(ext(Path::new("x.TMP")));
        assert!(!ext(Path::new("x.bak")));
    }
    #[test]
    fn adobe_filters_only_cache_formats_in_expected_folders() {
        assert!(adobe_cache_file(Path::new(
            r"C:\Users\u\AppData\Roaming\Adobe\Common\Media Cache Files\a.cfa"
        )));
        assert!(adobe_cache_file(Path::new(
            r"C:\Users\u\AppData\Local\Adobe\CameraRaw\Cache\a.dat"
        )));
        assert!(adobe_cache_file(Path::new(
            r"C:\Users\u\AppData\Local\Temp\Adobe\After Effects\25.0\Disk Cache - PC.noindex\a.aecache"
        )));
        assert!(!adobe_cache_file(Path::new(
            r"C:\Users\u\Adobe\Common\Media Cache Files\project.prproj"
        )));
        assert!(!adobe_cache_file(Path::new(r"C:\Users\u\Documents\a.cfa")));
        assert!(!adobe_cache_file(Path::new(
            r"C:\Users\u\AppData\Local\Adobe\CameraRaw\Defaults\a.dat"
        )));
    }
    #[test]
    fn existing_temp_path_has_no_reparse_ancestors() {
        assert!(no_reparse_ancestors(&env::temp_dir()));
    }
    #[test]
    fn changed_files_are_never_removed() {
        let id = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let base = env::temp_dir().join(format!("diskcare-studio-test-{id}"));
        fs::create_dir(&base).unwrap();
        let path = base.join("test.tmp");
        fs::write(&path, b"old").unwrap();
        let modified = fs::metadata(&path).unwrap().last_write_time();
        let item = Item {
            path: path.clone(),
            base: base.clone(),
            size: 3,
            kind: Kind::Temp,
            modified,
        };
        fs::write(&path, b"changed").unwrap();
        assert!(!still_valid(&item));
        fs::remove_dir_all(base).unwrap();
    }
    #[test]
    fn deletes_only_verified_fixture() {
        let id = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let base = env::temp_dir().join(format!("diskcare-delete-test-{id}"));
        fs::create_dir(&base).unwrap();
        let base = crate::canonical_test_path(&base);
        let path = base.join("test.tmp");
        fs::write(&path, b"fixture").unwrap();
        let item = Item {
            path: path.clone(),
            base: base.clone(),
            size: 7,
            kind: Kind::Temp,
            modified: fs::metadata(&path).unwrap().last_write_time(),
        };
        assert!(delete_valid(&item));
        assert!(!path.exists());
        fs::remove_dir_all(base).unwrap();
    }
}
