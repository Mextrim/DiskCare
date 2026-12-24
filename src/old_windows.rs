use crate::disks;
use std::{
    ffi::OsString,
    mem::{self, offset_of},
    os::windows::ffi::OsStringExt,
    path::{Component, Path, PathBuf},
    ptr,
    sync::atomic::{AtomicBool, Ordering},
};
use windows_sys::Win32::{
    Foundation::{
        CloseHandle, GetLastError, SetLastError, ERROR_NOT_ALL_ASSIGNED, ERROR_NO_MORE_FILES,
        HANDLE, INVALID_HANDLE_VALUE, LUID,
    },
    Security::{
        AdjustTokenPrivileges, LookupPrivilegeValueW, LUID_AND_ATTRIBUTES, SE_BACKUP_NAME,
        SE_PRIVILEGE_ENABLED, SE_RESTORE_NAME, TOKEN_ADJUST_PRIVILEGES, TOKEN_PRIVILEGES,
        TOKEN_QUERY,
    },
    Storage::FileSystem::*,
    System::{
        SystemInformation::GetSystemWindowsDirectoryW,
        Threading::{GetCurrentProcess, OpenProcessToken},
    },
};

struct Handle(HANDLE);
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            CloseHandle(self.0);
        }
    }
}

// Privileges are restored when the operation finishes. No ACLs or owners are changed.
struct Privileges {
    token: Handle,
    previous: Vec<TOKEN_PRIVILEGES>,
}
impl Privileges {
    fn enable(delete: bool) -> Result<Self, String> {
        unsafe {
            let mut token = ptr::null_mut();
            if OpenProcessToken(
                GetCurrentProcess(),
                TOKEN_ADJUST_PRIVILEGES | TOKEN_QUERY,
                &mut token,
            ) == 0
            {
                return Err(std::io::Error::last_os_error().to_string());
            }
            let mut guard = Self {
                token: Handle(token),
                previous: Vec::new(),
            };
            for name in [SE_BACKUP_NAME, SE_RESTORE_NAME]
                .into_iter()
                .take(if delete { 2 } else { 1 })
            {
                let mut luid: LUID = mem::zeroed();
                if LookupPrivilegeValueW(ptr::null(), name, &mut luid) == 0 {
                    return Err(std::io::Error::last_os_error().to_string());
                }
                let new = TOKEN_PRIVILEGES {
                    PrivilegeCount: 1,
                    Privileges: [LUID_AND_ATTRIBUTES {
                        Luid: luid,
                        Attributes: SE_PRIVILEGE_ENABLED,
                    }],
                };
                let mut previous: TOKEN_PRIVILEGES = mem::zeroed();
                let mut len = 0;
                SetLastError(0);
                let ok = AdjustTokenPrivileges(
                    token,
                    0,
                    &new,
                    mem::size_of::<TOKEN_PRIVILEGES>() as u32,
                    &mut previous,
                    &mut len,
                );
                let error = GetLastError();
                if ok == 0 || error == ERROR_NOT_ALL_ASSIGNED {
                    return Err("Не удалось включить необходимые права резервного копирования и восстановления.".into());
                }
                if previous.PrivilegeCount != 0 {
                    guard.previous.push(previous);
                }
            }
            Ok(guard)
        }
    }
}
impl Drop for Privileges {
    fn drop(&mut self) {
        unsafe {
            for previous in self.previous.iter().rev() {
                AdjustTokenPrivileges(
                    self.token.0,
                    0,
                    previous,
                    0,
                    ptr::null_mut(),
                    ptr::null_mut(),
                );
            }
        }
    }
}

fn system_old_path() -> Result<PathBuf, String> {
    let mut buffer = vec![0u16; 32768];
    let n =
        unsafe { GetSystemWindowsDirectoryW(buffer.as_mut_ptr(), buffer.len() as u32) } as usize;
    if n == 0 || n >= buffer.len() {
        return Err("Не удалось определить системный диск.".into());
    }
    let windows = PathBuf::from(OsString::from_wide(&buffer[..n]));
    let root = windows
        .parent()
        .ok_or("Не удалось определить корень системного диска.")?;
    let mut components = root.components();
    if !matches!(components.next(), Some(Component::Prefix(p)) if matches!(p.kind(), std::path::Prefix::Disk(_)))
        || !matches!(components.next(), Some(Component::RootDir))
        || components.next().is_some()
    {
        return Err("Неожиданный путь системного диска.".into());
    }
    Ok(root.join("Windows.old"))
}

fn extended(path: &Path) -> Vec<u16> {
    use std::os::windows::ffi::OsStrExt;
    let mut full = OsString::from(r"\\?\");
    full.push(path.as_os_str());
    full.encode_wide().chain(Some(0)).collect()
}

#[derive(Clone, Copy, PartialEq, Eq)]
pub struct Identity(u32, u32, u32);
struct Node {
    handle: Handle,
    info: BY_HANDLE_FILE_INFORMATION,
}
impl Node {
    fn open(path: &Path, delete: bool) -> Result<Self, String> {
        let requested = extended(path);
        unsafe {
            let h = CreateFileW(
                requested.as_ptr(),
                FILE_READ_ATTRIBUTES | FILE_LIST_DIRECTORY | if delete { DELETE } else { 0 },
                FILE_SHARE_READ | FILE_SHARE_WRITE,
                ptr::null(),
                OPEN_EXISTING,
                FILE_FLAG_BACKUP_SEMANTICS | FILE_FLAG_OPEN_REPARSE_POINT,
                ptr::null_mut(),
            );
            if h == INVALID_HANDLE_VALUE {
                return Err(std::io::Error::last_os_error().to_string());
            }
            let handle = Handle(h);
            // Verify the opened object before using its handle. An intermediate
            // directory may have been replaced with a junction.
            let mut final_path = vec![0u16; 512];
            let mut n = GetFinalPathNameByHandleW(
                h,
                final_path.as_mut_ptr(),
                final_path.len() as u32,
                FILE_NAME_NORMALIZED | VOLUME_NAME_DOS,
            ) as usize;
            if n >= final_path.len() && n < 32768 {
                final_path.resize(n + 1, 0);
                n = GetFinalPathNameByHandleW(
                    h,
                    final_path.as_mut_ptr(),
                    final_path.len() as u32,
                    FILE_NAME_NORMALIZED | VOLUME_NAME_DOS,
                ) as usize;
            }
            let fold = |c: u16| if (65..=90).contains(&c) { c + 32 } else { c };
            if n == 0
                || n >= final_path.len()
                || n + 1 != requested.len()
                || !final_path[..n]
                    .iter()
                    .copied()
                    .map(fold)
                    .eq(requested[..n].iter().copied().map(fold))
            {
                return Err("Путь файла изменился или ведёт за пределы ожидаемой папки.".into());
            }
            let mut info: BY_HANDLE_FILE_INFORMATION = mem::zeroed();
            if GetFileInformationByHandle(h, &mut info) == 0 {
                return Err(std::io::Error::last_os_error().to_string());
            }
            Ok(Self { handle, info })
        }
    }
    fn identity(&self) -> Identity {
        Identity(
            self.info.dwVolumeSerialNumber,
            self.info.nFileIndexHigh,
            self.info.nFileIndexLow,
        )
    }
    fn directory(&self) -> bool {
        self.info.dwFileAttributes & FILE_ATTRIBUTE_DIRECTORY != 0
    }
    fn reparse(&self) -> bool {
        self.info.dwFileAttributes & FILE_ATTRIBUTE_REPARSE_POINT != 0
    }
    fn mark_deleted(&self) -> bool {
        let info = FILE_DISPOSITION_INFO_EX {
            Flags: FILE_DISPOSITION_FLAG_DELETE | FILE_DISPOSITION_FLAG_IGNORE_READONLY_ATTRIBUTE,
        };
        unsafe {
            if SetFileInformationByHandle(
                self.handle.0,
                FileDispositionInfoEx,
                &info as *const _ as _,
                mem::size_of_val(&info) as u32,
            ) != 0
            {
                return true;
            }
            let fallback = FILE_DISPOSITION_INFO { DeleteFile: 1 };
            SetFileInformationByHandle(
                self.handle.0,
                FileDispositionInfo,
                &fallback as *const _ as _,
                mem::size_of_val(&fallback) as u32,
            ) != 0
        }
    }
}

fn valid_name(name: &[u16]) -> bool {
    !name.is_empty()
        && name != [b'.' as u16]
        && name != [b'.' as u16, b'.' as u16]
        && !name.iter().any(|&c| matches!(c, 0 | 47 | 58 | 92))
}

fn entries(node: &Node) -> Result<Vec<(OsString, u32, u64)>, String> {
    let mut result = Vec::new();
    // The buffer is aligned for FILE_ID_BOTH_DIR_INFO.
    let mut buffer = vec![0u64; 8192];
    let mut first = true;
    loop {
        let class = if first {
            FileIdBothDirectoryRestartInfo
        } else {
            FileIdBothDirectoryInfo
        };
        first = false;
        let ok = unsafe {
            GetFileInformationByHandleEx(
                node.handle.0,
                class,
                buffer.as_mut_ptr() as _,
                (buffer.len() * 8) as u32,
            )
        };
        if ok == 0 {
            let err = unsafe { GetLastError() };
            if err == ERROR_NO_MORE_FILES {
                break;
            }
            return Err(std::io::Error::from_raw_os_error(err as i32).to_string());
        }
        let capacity = buffer.len() * 8;
        let mut offset = 0usize;
        loop {
            let name_offset = offset + offset_of!(FILE_ID_BOTH_DIR_INFO, FileName);
            if !offset.is_multiple_of(mem::align_of::<FILE_ID_BOTH_DIR_INFO>())
                || offset + mem::size_of::<FILE_ID_BOTH_DIR_INFO>() > capacity
                || name_offset > capacity
            {
                return Err("Некорректная запись каталога.".into());
            }
            let entry = unsafe {
                &*((buffer.as_ptr() as *const u8).add(offset) as *const FILE_ID_BOTH_DIR_INFO)
            };
            let len = entry.FileNameLength as usize;
            if !len.is_multiple_of(2) || len > capacity - name_offset {
                return Err("Некорректное имя файла.".into());
            }
            let name = unsafe {
                std::slice::from_raw_parts(
                    (buffer.as_ptr() as *const u8).add(name_offset) as *const u16,
                    len / 2,
                )
            };
            if valid_name(name) {
                result.push((
                    OsString::from_wide(name),
                    entry.FileAttributes,
                    entry.EndOfFile.max(0) as u64,
                ));
            }
            let next = entry.NextEntryOffset as usize;
            if next == 0 {
                break;
            }
            if next < offset_of!(FILE_ID_BOTH_DIR_INFO, FileName) + len || next > capacity - offset
            {
                return Err("Некорректное смещение каталога.".into());
            }
            offset += next;
        }
    }
    Ok(result)
}

#[derive(Default, Clone, Copy)]
pub struct Summary {
    pub files: u64,
    pub bytes: u64,
    pub links: u64,
    pub skipped: u64,
}
fn walk(
    path: &Path,
    node: &Node,
    delete: bool,
    depth: usize,
    summary: &mut Summary,
    cancel: Option<&AtomicBool>,
) {
    if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
        return;
    }
    if depth > 256 {
        summary.skipped += 1;
        return;
    }
    if node.reparse() {
        summary.links += 1;
    } else if node.directory() {
        let Ok(children) = entries(node) else {
            summary.skipped += 1;
            return;
        };
        for (name, _, _) in children {
            if cancel.is_some_and(|c| c.load(Ordering::Relaxed)) {
                return;
            }
            let child_path = path.join(name);
            match Node::open(&child_path, delete) {
                Ok(child) => walk(&child_path, &child, delete, depth + 1, summary, cancel),
                Err(_) => summary.skipped += 1,
            }
        }
    } else {
        summary.files += 1;
        summary.bytes = summary.bytes.saturating_add(
            ((node.info.nFileSizeHigh as u64) << 32) | node.info.nFileSizeLow as u64,
        );
    }
    if delete && !node.mark_deleted() {
        summary.skipped += 1;
    }
}

pub fn preview(cancel: &AtomicBool) -> Result<(Identity, Summary), String> {
    if !disks::elevated() {
        return Err("Нужны права администратора.".into());
    }
    let _privileges = Privileges::enable(false)?;
    let path = system_old_path()?;
    let root = Node::open(&path, false)
        .map_err(|e| format!("Windows.old не найдена или недоступна. {e}"))?;
    if !root.directory() || root.reparse() {
        return Err("Windows.old отсутствует или является ссылкой.".into());
    }
    let mut summary = Summary::default();
    walk(&path, &root, false, 0, &mut summary, Some(cancel));
    if cancel.load(Ordering::Relaxed) {
        return Err("Проверка остановлена.".into());
    }
    Ok((root.identity(), summary))
}

pub fn remove(expected: Identity) -> Result<Summary, String> {
    if !disks::elevated() {
        return Err("Нужны права администратора.".into());
    }
    let _privileges = Privileges::enable(true)?;
    let path = system_old_path()?;
    let root = Node::open(&path, true)?;
    if !root.directory() || root.reparse() || root.identity() != expected {
        return Err("Папка Windows.old изменилась. Повторите проверку.".into());
    }
    let mut summary = Summary::default();
    walk(&path, &root, true, 0, &mut summary, None);
    Ok(summary)
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn names_cannot_escape_directory() {
        assert!(valid_name(&[b'a' as u16]));
        for name in [
            vec![46],
            vec![46, 46],
            vec![92],
            vec![47],
            vec![58],
            vec![0],
        ] {
            assert!(!valid_name(&name));
        }
    }
    #[test]
    fn walks_only_the_fixture_and_removes_it() {
        let base = std::env::temp_dir().join(format!("diskcare-old-test-{}", std::process::id()));
        std::fs::create_dir(&base).unwrap();
        let base = crate::canonical_test_path(&base);
        std::fs::create_dir(base.join("nested")).unwrap();
        let sample = base.join("nested").join("sample.bin");
        std::fs::write(&sample, b"sample").unwrap();
        let mut permissions = std::fs::metadata(&sample).unwrap().permissions();
        permissions.set_readonly(true);
        std::fs::set_permissions(&sample, permissions).unwrap();
        let root = Node::open(&base, false).unwrap();
        let mut preview = Summary::default();
        walk(&base, &root, false, 0, &mut preview, None);
        assert_eq!((preview.files, preview.bytes, preview.skipped), (1, 6, 0));
        drop(root);
        let root = Node::open(&base, true).unwrap();
        let mut removed = Summary::default();
        walk(&base, &root, true, 0, &mut removed, None);
        drop(root);
        assert_eq!(removed.skipped, 0);
        assert!(!base.exists());
    }
    #[test]
    fn reparse_directory_does_not_follow_target() {
        let base = std::env::temp_dir().join(format!("diskcare-link-test-{}", std::process::id()));
        std::fs::create_dir(&base).unwrap();
        let base = crate::canonical_test_path(&base);
        let tree = base.join("tree");
        let outside = base.join("outside");
        std::fs::create_dir(&tree).unwrap();
        std::fs::create_dir(&outside).unwrap();
        std::fs::write(outside.join("keep.txt"), b"keep").unwrap();
        if std::os::windows::fs::symlink_dir(&outside, tree.join("link")).is_ok() {
            let root = Node::open(&tree, true).unwrap();
            let mut summary = Summary::default();
            walk(&tree, &root, true, 0, &mut summary, None);
            drop(root);
            assert_eq!(summary.links, 1);
            assert_eq!(summary.skipped, 0);
            assert!(!tree.exists());
            assert!(outside.join("keep.txt").exists());
        }
        std::fs::remove_dir_all(&base).unwrap();
    }
}
