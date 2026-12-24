use crate::disks;
use std::{
    cmp::Reverse,
    collections::BinaryHeap,
    fs,
    os::windows::fs::MetadataExt,
    path::{Path, PathBuf},
    sync::atomic::{AtomicBool, Ordering},
    time::{Duration, Instant},
};
use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};

const REPARSE: u32 = 0x400;
const TOP_FILES: usize = 100;
const TOP_FOLDERS: usize = 100;

pub struct Group {
    pub path: PathBuf,
    pub bytes: u64,
    pub files: u64,
    pub root_files: bool,
}
pub struct LargeFile {
    pub path: PathBuf,
    pub bytes: u64,
}
pub struct Report {
    pub root: PathBuf,
    pub groups: Vec<Group>,
    pub largest: Vec<LargeFile>,
    pub bytes: u64,
    pub files: u64,
    pub skipped: u64,
    pub stopped: bool,
}

fn record(
    report: &mut Report,
    group: usize,
    path: PathBuf,
    bytes: u64,
    largest: &mut BinaryHeap<Reverse<(u64, PathBuf)>>,
) {
    report.bytes = report.bytes.saturating_add(bytes);
    report.files += 1;
    report.groups[group].bytes = report.groups[group].bytes.saturating_add(bytes);
    report.groups[group].files += 1;
    if largest.len() < TOP_FILES {
        largest.push(Reverse((bytes, path)));
    } else if largest.peek().is_some_and(|v| bytes > v.0 .0) {
        largest.pop();
        largest.push(Reverse((bytes, path)));
    }
}

pub fn analyze(
    root: PathBuf,
    cancel: &AtomicBool,
    mut progress: impl FnMut(u64, u64),
) -> Result<Report, String> {
    let meta = fs::symlink_metadata(&root).map_err(|e| e.to_string())?;
    if !root.is_absolute() || !meta.is_dir() || meta.file_attributes() & REPARSE != 0 {
        return Err("Выберите обычную папку на локальном диске.".into());
    }
    let mut report = Report {
        root: root.clone(),
        groups: vec![Group {
            path: root.clone(),
            bytes: 0,
            files: 0,
            root_files: true,
        }],
        largest: vec![],
        bytes: 0,
        files: 0,
        skipped: 0,
        stopped: false,
    };
    let mut largest = BinaryHeap::new();
    let mut pending = vec![(root, 0usize)];
    let mut last_update = Instant::now();
    while let Some((dir, group)) = pending.pop() {
        if cancel.load(Ordering::Relaxed) {
            report.stopped = true;
            break;
        }
        // Check again before entering each directory. Reparse points are never traversed.
        match fs::symlink_metadata(&dir) {
            Ok(m) if m.is_dir() && m.file_attributes() & REPARSE == 0 => {}
            _ => {
                report.skipped += 1;
                continue;
            }
        }
        let entries = match fs::read_dir(&dir) {
            Ok(e) => e,
            Err(_) => {
                report.skipped += 1;
                continue;
            }
        };
        for entry in entries {
            if cancel.load(Ordering::Relaxed) {
                report.stopped = true;
                break;
            }
            let Ok(entry) = entry else {
                report.skipped += 1;
                continue;
            };
            let path = entry.path();
            let Ok(meta) = fs::symlink_metadata(&path) else {
                report.skipped += 1;
                continue;
            };
            if meta.file_attributes() & REPARSE != 0 {
                report.skipped += 1;
                continue;
            }
            if meta.is_dir() {
                let index = if group == 0 && dir == report.root {
                    let index = report.groups.len();
                    report.groups.push(Group {
                        path: path.clone(),
                        bytes: 0,
                        files: 0,
                        root_files: false,
                    });
                    index
                } else {
                    group
                };
                pending.push((path, index));
            } else if meta.is_file() {
                record(&mut report, group, path, meta.len(), &mut largest);
            }
            if last_update.elapsed() >= Duration::from_millis(300) {
                progress(report.files, report.bytes);
                last_update = Instant::now();
            }
        }
    }
    report.groups.sort_by_key(|g| Reverse(g.bytes));
    report.groups.truncate(TOP_FOLDERS);
    report.largest = largest
        .into_iter()
        .map(|Reverse((bytes, path))| LargeFile { path, bytes })
        .collect();
    report.largest.sort_by_key(|f| Reverse(f.bytes));
    Ok(report)
}

pub fn open_folder(path: &Path) -> Result<(), String> {
    let meta = fs::symlink_metadata(path).map_err(|e| e.to_string())?;
    if !path.is_absolute() || !meta.is_dir() || meta.file_attributes() & REPARSE != 0 {
        return Err("Папка недоступна.".into());
    }
    let result = unsafe {
        ShellExecuteW(
            std::ptr::null_mut(),
            disks::wide("open").as_ptr(),
            disks::wide(path.as_os_str()).as_ptr(),
            std::ptr::null(),
            std::ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    if result as isize <= 32 {
        Err("Не удалось открыть папку.".into())
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn groups_and_ranks_fixture() {
        let id = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!("diskcare-space-test-{id}"));
        fs::create_dir(&root).unwrap();
        fs::create_dir_all(root.join("folder").join("nested")).unwrap();
        fs::write(root.join("root.txt"), b"12").unwrap();
        fs::write(
            root.join("folder").join("nested").join("large.txt"),
            b"123456",
        )
        .unwrap();
        let report = analyze(root.clone(), &AtomicBool::new(false), |_, _| {}).unwrap();
        assert_eq!((report.files, report.bytes, report.skipped), (2, 8, 0));
        assert_eq!(report.groups[0].bytes, 6);
        assert_eq!(report.largest[0].bytes, 6);
        let stopped = analyze(root.clone(), &AtomicBool::new(true), |_, _| {}).unwrap();
        assert!(stopped.stopped);
        fs::remove_dir_all(root).unwrap();
    }
}
