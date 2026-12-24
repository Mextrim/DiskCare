use std::{
    collections::BTreeMap,
    ffi::OsStr,
    fs, mem,
    os::windows::{ffi::OsStrExt, fs::MetadataExt},
    path::{Path, PathBuf},
    ptr,
    sync::atomic::{AtomicBool, Ordering},
};
use windows_sys::Win32::{
    Foundation::{
        CloseHandle, GetLastError, ERROR_MORE_DATA, GENERIC_READ, GENERIC_WRITE, HANDLE,
        INVALID_HANDLE_VALUE,
    },
    Storage::FileSystem::*,
    System::{Ioctl::*, IO::DeviceIoControl},
    UI::{
        Shell::{IsUserAnAdmin, ShellExecuteW},
        WindowsAndMessaging::SW_SHOWNORMAL,
    },
};

pub fn wide(s: impl AsRef<OsStr>) -> Vec<u16> {
    s.as_ref().encode_wide().chain(Some(0)).collect()
}

struct Handle(HANDLE);
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}
fn open(path: &Path, access: u32, share: u32, flags: u32) -> Option<Handle> {
    let path = wide(path);
    let h = unsafe {
        CreateFileW(
            path.as_ptr(),
            access,
            share,
            ptr::null(),
            OPEN_EXISTING,
            flags,
            ptr::null_mut(),
        )
    };
    if h == INVALID_HANDLE_VALUE {
        None
    } else {
        Some(Handle(h))
    }
}
fn volume_path(letter: char) -> PathBuf {
    PathBuf::from(format!(r"\\.\{letter}:"))
}
fn root(letter: char) -> PathBuf {
    PathBuf::from(format!("{letter}:\\"))
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Media {
    Hdd,
    NoSeek,
    Unknown,
}
impl Media {
    pub fn label(self) -> &'static str {
        match self {
            Self::Hdd => "HDD",
            Self::NoSeek => "Без задержки поиска",
            Self::Unknown => "Тип не определён",
        }
    }
}
#[derive(Clone, Debug)]
pub struct Drive {
    pub letter: char,
    pub label: String,
    pub fs: String,
    pub total: u64,
    pub free: u64,
    pub media: Media,
}
impl Drive {
    pub fn root(&self) -> PathBuf {
        root(self.letter)
    }
    pub fn can_optimize(&self) -> bool {
        self.fs.eq_ignore_ascii_case("NTFS") && self.media == Media::Hdd
    }
}

fn media(letter: char) -> Media {
    let Some(h) = open(
        &volume_path(letter),
        0,
        FILE_SHARE_READ | FILE_SHARE_WRITE,
        0,
    ) else {
        return Media::Unknown;
    };
    let query = STORAGE_PROPERTY_QUERY {
        PropertyId: StorageDeviceSeekPenaltyProperty,
        QueryType: PropertyStandardQuery,
        AdditionalParameters: [0],
    };
    let mut result: DEVICE_SEEK_PENALTY_DESCRIPTOR = unsafe { mem::zeroed() };
    let mut bytes = 0;
    let ok = unsafe {
        DeviceIoControl(
            h.0,
            IOCTL_STORAGE_QUERY_PROPERTY,
            (&query as *const STORAGE_PROPERTY_QUERY).cast(),
            mem::size_of_val(&query) as u32,
            (&mut result as *mut DEVICE_SEEK_PENALTY_DESCRIPTOR).cast(),
            mem::size_of_val(&result) as u32,
            &mut bytes,
            ptr::null_mut(),
        )
    };
    if ok == 0 || bytes < 9 || result.Size < 9 {
        Media::Unknown
    } else if result.IncursSeekPenalty != 0 {
        Media::Hdd
    } else {
        Media::NoSeek
    }
}

pub fn list() -> Vec<Drive> {
    unsafe {
        let n = GetLogicalDriveStringsW(0, ptr::null_mut());
        if n == 0 {
            return vec![];
        }
        let mut buf = vec![0u16; n as usize + 1];
        let n = GetLogicalDriveStringsW(buf.len() as u32, buf.as_mut_ptr());
        if n == 0 || n as usize >= buf.len() {
            return vec![];
        }
        buf.split(|&v| v == 0)
            .filter(|s| !s.is_empty())
            .filter_map(|s| {
                let mut w = s.to_vec();
                w.push(0);
                if !matches!(GetDriveTypeW(w.as_ptr()), 2 | 3) {
                    return None;
                }
                let name = String::from_utf16(s).ok()?;
                let letter = name.chars().next()?.to_ascii_uppercase();
                if !letter.is_ascii_alphabetic() {
                    return None;
                }
                let (mut avail, mut total, mut free) = (0, 0, 0);
                if GetDiskFreeSpaceExW(w.as_ptr(), &mut avail, &mut total, &mut free) == 0 {
                    return None;
                }
                let mut label = [0u16; 261];
                let mut fsname = [0u16; 64];
                GetVolumeInformationW(
                    w.as_ptr(),
                    label.as_mut_ptr(),
                    label.len() as u32,
                    ptr::null_mut(),
                    ptr::null_mut(),
                    ptr::null_mut(),
                    fsname.as_mut_ptr(),
                    fsname.len() as u32,
                );
                let decode = |a: &[u16]| {
                    String::from_utf16_lossy(
                        &a[..a.iter().position(|&x| x == 0).unwrap_or(a.len())],
                    )
                };
                Some(Drive {
                    letter,
                    label: decode(&label),
                    fs: decode(&fsname),
                    total,
                    free,
                    media: media(letter),
                })
            })
            .collect()
    }
}

pub fn elevated() -> bool {
    unsafe { IsUserAnAdmin() != 0 }
}
pub fn restart_for_optimization(all: bool, letter: Option<char>) -> Result<(), String> {
    if all {
        restart("--optimize-all")
    } else if let Some(letter) = letter.filter(|c| c.is_ascii_uppercase()) {
        restart(&format!("--optimize-drive-{letter}"))
    } else {
        Err("Не выбран диск.".into())
    }
}
pub fn restart_for_drivers() -> Result<(), String> {
    restart("--admin-drivers")
}
pub fn restart_for_old_windows() -> Result<(), String> {
    restart("--admin-old-windows")
}
fn restart(mode: &str) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let verb = wide("runas");
    let exe = wide(exe);
    let args = wide(mode);
    let result = unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            verb.as_ptr(),
            exe.as_ptr(),
            args.as_ptr(),
            ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    if result as isize <= 32 {
        Err("Запуск с правами администратора отменён или не удался.".into())
    } else {
        Ok(())
    }
}

fn ignored_root(name: &str) -> bool {
    let s = name.to_ascii_lowercase();
    s.starts_with('$')
        || matches!(
            s.as_str(),
            "windows"
                | "program files"
                | "program files (x86)"
                | "programdata"
                | "system volume information"
                | "recovery"
                | "windowsapps"
                | "wpsystem"
                | "perflogs"
        )
}
fn safe_meta(m: &fs::Metadata) -> bool {
    // Hidden, system, reparse, sparse, compressed, offline and encrypted files are excluded.
    m.file_attributes() & (0x2 | 0x4 | 0x400 | 0x200 | 0x800 | 0x1000 | 0x4000) == 0
}
fn eligible(path: &Path, m: &fs::Metadata) -> bool {
    if !m.is_file() || !safe_meta(m) || !(1_048_576..=268_435_456).contains(&m.len()) {
        return false;
    }
    !path
        .extension()
        .and_then(OsStr::to_str)
        .map(|s| {
            matches!(
                s.to_ascii_lowercase().as_str(),
                "sys"
                    | "dll"
                    | "exe"
                    | "msi"
                    | "vhd"
                    | "vhdx"
                    | "vmdk"
                    | "ost"
                    | "pst"
                    | "db"
                    | "sqlite"
                    | "bak"
            )
        })
        .unwrap_or(false)
}

#[derive(Debug, Default, Clone)]
pub struct Stats {
    pub inspected: u64,
    pub fragmented: u64,
    pub moved: u64,
    pub partial: u64,
    pub skipped: u64,
    pub failed_drives: u64,
    pub stopped: bool,
}
impl Stats {
    pub fn merge(&mut self, other: &Self) {
        self.inspected = self.inspected.saturating_add(other.inspected);
        self.fragmented = self.fragmented.saturating_add(other.fragmented);
        self.moved = self.moved.saturating_add(other.moved);
        self.partial = self.partial.saturating_add(other.partial);
        self.skipped = self.skipped.saturating_add(other.skipped);
        self.failed_drives = self.failed_drives.saturating_add(other.failed_drives);
        self.stopped |= other.stopped;
    }
}

#[derive(Debug, Clone, Copy)]
struct Extent {
    vcn: i64,
    end: i64,
    lcn: i64,
}
fn parse_extents(buf: &[u64], bytes: usize) -> Option<Vec<Extent>> {
    if bytes < 16 || bytes > buf.len() * 8 {
        return None;
    }
    let count = buf[0] as u32 as usize;
    if count == 0 || count > (bytes - 16) / 16 || buf[1] != 0 {
        return None;
    }
    let mut start = 0i64;
    let mut out = Vec::with_capacity(count);
    for i in 0..count {
        let end = buf[2 + 2 * i] as i64;
        let lcn = buf[3 + 2 * i] as i64;
        if end <= start || lcn < 0 {
            return None;
        }
        out.push(Extent {
            vcn: start,
            end,
            lcn,
        });
        start = end;
    }
    Some(out)
}
fn extents(h: HANDLE) -> Option<Vec<Extent>> {
    let input = 0i64;
    let mut buf = vec![0u64; 8194];
    let mut bytes = 0;
    let ok = unsafe {
        DeviceIoControl(
            h,
            FSCTL_GET_RETRIEVAL_POINTERS,
            (&input as *const i64).cast(),
            8,
            buf.as_mut_ptr().cast(),
            (buf.len() * 8) as u32,
            &mut bytes,
            ptr::null_mut(),
        )
    };
    if ok == 0 {
        return None;
    }
    parse_extents(&buf, bytes as usize)
}
fn fragmented(e: &[Extent]) -> bool {
    e.windows(2)
        .any(|p| p[0].lcn.checked_add(p[0].end - p[0].vcn) != Some(p[1].lcn))
}

// Free ranges from a bounded bitmap snapshot. A stale snapshot can cause a move to fail.
// The filesystem validates every requested destination. Reserved ranges are never reused.
#[derive(Default)]
struct FreeRuns(BTreeMap<u64, Vec<u64>>);
impl FreeRuns {
    fn add(&mut self, start: u64, len: u64) {
        if len != 0 {
            self.0.entry(len).or_default().push(start);
        }
    }
    fn reserve(&mut self, needed: u64) -> Option<u64> {
        let len = *self.0.range(needed..).next()?.0;
        let list = self.0.get_mut(&len)?;
        let start = list.pop()?;
        if list.is_empty() {
            self.0.remove(&len);
        }
        self.add(start.checked_add(needed)?, len - needed);
        Some(start)
    }
}
fn bitmap(h: HANDLE) -> Result<FreeRuns, String> {
    let start = 0i64;
    // 16 MiB covers up to 512 GiB at a 4 KiB cluster size.
    let mut buf = vec![0u64; (16 * 1024 * 1024 + 16) / 8];
    let mut bytes = 0;
    let ok = unsafe {
        DeviceIoControl(
            h,
            FSCTL_GET_VOLUME_BITMAP,
            (&start as *const i64).cast(),
            8,
            buf.as_mut_ptr().cast(),
            (buf.len() * 8) as u32,
            &mut bytes,
            ptr::null_mut(),
        )
    };
    if ok == 0 && unsafe { GetLastError() } != ERROR_MORE_DATA {
        return Err(
            "Не удалось прочитать карту свободных кластеров. Проверьте права администратора."
                .into(),
        );
    }
    if bytes < 16 || buf[0] != 0 {
        return Err("Некорректная карта тома.".into());
    }
    let bits = ((bytes as usize - 16) * 8).min(buf[1] as usize);
    let mut runs = FreeRuns::default();
    let mut begin = None;
    let mut count = 0;
    for i in 0..bits {
        let allocated = (buf[2 + i / 64] >> (i % 64)) & 1 != 0;
        if !allocated && begin.is_none() {
            begin = Some(i);
        }
        if allocated {
            if let Some(b) = begin.take() {
                runs.add(b as u64, (i - b) as u64);
                count += 1;
                if count >= 250_000 {
                    break;
                }
            }
        }
    }
    if count < 250_000 {
        if let Some(b) = begin {
            runs.add(b as u64, (bits - b) as u64);
        }
    }
    Ok(runs)
}

fn move_file(
    volume: HANDLE,
    file: HANDLE,
    ext: &[Extent],
    target: u64,
    cancel: &AtomicBool,
) -> (bool, bool) {
    let mut moved_any = false;
    for e in ext {
        if cancel.load(Ordering::Relaxed) {
            return (false, moved_any);
        }
        let Ok(count) = u32::try_from(e.end - e.vcn) else {
            return (false, moved_any);
        };
        let Some(lcn) = target
            .checked_add(e.vcn as u64)
            .and_then(|v| i64::try_from(v).ok())
        else {
            return (false, moved_any);
        };
        let data = MOVE_FILE_DATA {
            FileHandle: file,
            StartingVcn: e.vcn,
            StartingLcn: lcn,
            ClusterCount: count,
        };
        let mut bytes = 0;
        let ok = unsafe {
            DeviceIoControl(
                volume,
                FSCTL_MOVE_FILE,
                (&data as *const MOVE_FILE_DATA).cast(),
                mem::size_of_val(&data) as u32,
                ptr::null_mut(),
                0,
                &mut bytes,
                ptr::null_mut(),
            )
        };
        if ok == 0 {
            return (false, moved_any);
        }
        moved_any = true;
    }
    let verified = extents(file).map(|e| !fragmented(&e)).unwrap_or(false);
    (verified, moved_any)
}

pub fn process(
    drive: &Drive,
    optimize: bool,
    cancel: &AtomicBool,
    mut progress: impl FnMut(&Stats),
) -> Result<Stats, String> {
    let current = list()
        .into_iter()
        .find(|d| d.letter == drive.letter)
        .ok_or("Диск недоступен.")?;
    if !current.fs.eq_ignore_ascii_case("NTFS") {
        return Err("Анализ фрагментации доступен для NTFS.".into());
    }
    if optimize && (!elevated() || !current.can_optimize()) {
        return Err("Нужны права администратора и подтверждённый HDD с NTFS.".into());
    }
    let volume = if optimize {
        Some(
            open(
                &volume_path(drive.letter),
                GENERIC_READ | GENERIC_WRITE,
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                0,
            )
            .ok_or("Не удалось открыть том для оптимизации.")?,
        )
    } else {
        None
    };
    let mut free = if let Some(v) = &volume {
        Some(bitmap(v.0)?)
    } else {
        None
    };
    let base = current.root();
    let mut dirs = vec![base.clone()];
    let mut stats = Stats::default();
    while let Some(dir) = dirs.pop() {
        if cancel.load(Ordering::Relaxed) {
            stats.stopped = true;
            break;
        }
        let Ok(entries) = fs::read_dir(&dir) else {
            stats.skipped += 1;
            continue;
        };
        for entry in entries {
            if cancel.load(Ordering::Relaxed) {
                stats.stopped = true;
                progress(&stats);
                return Ok(stats);
            }
            let Ok(entry) = entry else {
                stats.skipped += 1;
                continue;
            };
            let path = entry.path();
            if dir == base
                && path
                    .file_name()
                    .and_then(OsStr::to_str)
                    .map(ignored_root)
                    .unwrap_or(true)
            {
                continue;
            }
            let Ok(meta) = fs::symlink_metadata(&path) else {
                stats.skipped += 1;
                continue;
            };
            if !safe_meta(&meta) {
                continue;
            }
            if meta.is_dir() {
                dirs.push(path);
                continue;
            }
            if !eligible(&path, &meta) {
                continue;
            }
            stats.inspected += 1;
            // Deny shared writes/deletes while querying or moving this file.
            let Some(file) = open(
                &path,
                FILE_READ_ATTRIBUTES,
                FILE_SHARE_READ,
                FILE_FLAG_OPEN_REPARSE_POINT,
            ) else {
                stats.skipped += 1;
                continue;
            };
            let mut info: BY_HANDLE_FILE_INFORMATION = unsafe { mem::zeroed() };
            if unsafe { GetFileInformationByHandle(file.0, &mut info) } == 0
                || info.nNumberOfLinks != 1
                || info.dwFileAttributes & (0x2 | 0x4 | 0x400 | 0x200 | 0x800 | 0x1000 | 0x4000)
                    != 0
            {
                stats.skipped += 1;
                continue;
            }
            let Some(ext) = extents(file.0) else {
                stats.skipped += 1;
                continue;
            };
            if fragmented(&ext) {
                stats.fragmented += 1;
                if let (Some(v), Some(runs)) = (&volume, &mut free) {
                    let clusters = ext.last().map(|e| e.end as u64).unwrap_or(0);
                    if clusters != 0 && clusters <= u32::MAX as u64 {
                        if let Some(target) = runs.reserve(clusters) {
                            let (ok, changed) = move_file(v.0, file.0, &ext, target, cancel);
                            if ok {
                                stats.moved += 1;
                            } else if changed {
                                stats.partial += 1;
                            } else {
                                stats.skipped += 1;
                            }
                        } else {
                            stats.skipped += 1;
                        }
                    }
                }
            }
            if stats.inspected % 50 == 0 {
                progress(&stats);
            }
        }
    }
    stats.stopped |= cancel.load(Ordering::Relaxed);
    progress(&stats);
    Ok(stats)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn merges_progress_and_failures() {
        let mut total = Stats {
            inspected: 10,
            moved: 2,
            failed_drives: 1,
            ..Stats::default()
        };
        total.merge(&Stats {
            inspected: 5,
            fragmented: 3,
            stopped: true,
            ..Stats::default()
        });
        assert_eq!(
            (
                total.inspected,
                total.fragmented,
                total.moved,
                total.failed_drives
            ),
            (15, 3, 2, 1)
        );
        assert!(total.stopped);
    }
    #[test]
    fn free_ranges_are_reserved_once() {
        let mut f = FreeRuns::default();
        f.add(10, 8);
        f.add(50, 3);
        assert_eq!(f.reserve(3), Some(50));
        assert_eq!(f.reserve(5), Some(10));
        assert_eq!(f.reserve(3), Some(15));
        assert_eq!(f.reserve(1), None);
    }
    #[test]
    fn extent_parser_checks_bounds_and_sparse() {
        let b = [2, 0, 3, 10, 6, 20];
        let e = parse_extents(&b, 48).unwrap();
        assert!(fragmented(&e));
        assert!(parse_extents(&b, 32).is_none());
        assert!(parse_extents(&[1, 0, 3, u64::MAX], 32).is_none());
    }
}
