use std::io::Write;

pub(super) fn report(message: &str, notify: bool) {
    let mut location = String::new();
    if let Some(root) = std::env::var_os("LOCALAPPDATA") {
        let dir = std::path::PathBuf::from(root).join("DiskCare");
        if std::fs::create_dir_all(&dir).is_ok() {
            let path = dir.join("crash.log");
            if let Ok(mut file) = std::fs::OpenOptions::new()
                .create(true)
                .append(true)
                .open(&path)
            {
                let _ = writeln!(file, "{:?} · {message}", std::time::SystemTime::now());
                location = format!("\nЖурнал: {}", path.display());
            }
        }
    }
    if notify {
        unsafe {
            use windows_sys::Win32::UI::WindowsAndMessaging::{MessageBoxW, MB_ICONERROR, MB_OK};
            MessageBoxW(
                std::ptr::null_mut(),
                crate::disks::wide(format!("Ошибка DiskCare: {message}{location}")).as_ptr(),
                crate::disks::wide("DiskCare").as_ptr(),
                MB_OK | MB_ICONERROR,
            );
        }
    }
}

pub(super) fn install() {
    let previous = std::panic::take_hook();
    std::panic::set_hook(Box::new(move |info| {
        let main_thread = std::thread::current().name() == Some("main");
        report(&info.to_string(), main_thread && !cfg!(debug_assertions));
        previous(info);
    }));
}
