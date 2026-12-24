use super::*;
use sha2::{Digest, Sha256};
use std::{
    fs,
    path::{Path, PathBuf},
    process::Command,
    ptr,
    time::Instant,
};
use windows_sys::Win32::{
    Foundation::{CloseHandle, WAIT_OBJECT_0},
    Networking::WinHttp::*,
    System::Threading::{OpenProcess, WaitForSingleObject, PROCESS_SYNCHRONIZE},
};

const REPO: &str = "Mextrim/DiskCare";
const MAX_EXE: usize = 100 * 1024 * 1024;
const VERSION: &str = env!("CARGO_PKG_VERSION");
const CHECK_INTERVAL: Duration = Duration::from_secs(15 * 60);

struct Handle(*mut std::ffi::c_void);
impl Drop for Handle {
    fn drop(&mut self) {
        unsafe {
            WinHttpCloseHandle(self.0);
        }
    }
}
fn error() -> String {
    std::io::Error::last_os_error().to_string()
}

#[derive(Debug)]
enum RequestError {
    Status(u32),
    Other(String),
}
impl From<String> for RequestError {
    fn from(message: String) -> Self {
        Self::Other(message)
    }
}
impl From<&str> for RequestError {
    fn from(message: &str) -> Self {
        Self::Other(message.into())
    }
}
impl From<RequestError> for String {
    fn from(error: RequestError) -> Self {
        match error {
            RequestError::Status(404) => {
                "GitHub вернул HTTP 404. Проверьте доступность публичного репозитория и релиза."
                    .into()
            }
            RequestError::Status(403 | 429) => {
                "GitHub ограничил запросы. Повторите проверку позже.".into()
            }
            RequestError::Status(status) => format!("GitHub ответил HTTP {status}."),
            RequestError::Other(message) => message,
        }
    }
}

fn get(host: &str, path: &str, limit: usize) -> Result<Vec<u8>, RequestError> {
    unsafe {
        let session = WinHttpOpen(
            disks::wide(concat!("DiskCare/", env!("CARGO_PKG_VERSION"))).as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            ptr::null(),
            ptr::null(),
            0,
        );
        if session.is_null() {
            return Err(error().into());
        }
        let session = Handle(session);
        WinHttpSetTimeouts(session.0, 15000, 15000, 30000, 60000);
        let conn = WinHttpConnect(session.0, disks::wide(host).as_ptr(), 443, 0);
        if conn.is_null() {
            return Err(error().into());
        }
        let conn = Handle(conn);
        let request = WinHttpOpenRequest(
            conn.0,
            disks::wide("GET").as_ptr(),
            disks::wide(path).as_ptr(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if request.is_null() {
            return Err(error().into());
        }
        let request = Handle(request);
        let policy = WINHTTP_OPTION_REDIRECT_POLICY_DISALLOW_HTTPS_TO_HTTP;
        if WinHttpSetOption(
            request.0,
            WINHTTP_OPTION_REDIRECT_POLICY,
            &policy as *const _ as _,
            std::mem::size_of::<u32>() as u32,
        ) == 0
            || WinHttpSendRequest(request.0, ptr::null(), 0, ptr::null(), 0, 0, 0) == 0
            || WinHttpReceiveResponse(request.0, ptr::null_mut()) == 0
        {
            return Err(error().into());
        }
        let mut status = 0u32;
        let mut len = std::mem::size_of::<u32>() as u32;
        if WinHttpQueryHeaders(
            request.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            ptr::null(),
            &mut status as *mut _ as _,
            &mut len,
            ptr::null_mut(),
        ) == 0
        {
            return Err(error().into());
        }
        if status != 200 {
            return Err(RequestError::Status(status));
        }
        let mut data = Vec::new();
        let mut buffer = [0u8; 16384];
        loop {
            let mut read = 0;
            if WinHttpReadData(
                request.0,
                buffer.as_mut_ptr() as _,
                buffer.len() as u32,
                &mut read,
            ) == 0
            {
                return Err(error().into());
            }
            if read == 0 {
                break;
            }
            if data.len() + read as usize > limit {
                return Err("Ответ превышает допустимый размер.".into());
            }
            data.extend_from_slice(&buffer[..read as usize]);
        }
        Ok(data)
    }
}

fn version(s: &str) -> Option<(u32, u32, u32)> {
    let mut parts = s.split('.');
    let mut next = || {
        let p = parts.next()?;
        if p.is_empty() || !p.bytes().all(|b| b.is_ascii_digit()) {
            return None;
        }
        p.parse::<u32>().ok()
    };
    let result = (next()?, next()?, next()?);
    if parts.next().is_some() {
        None
    } else {
        Some(result)
    }
}
fn valid_hash(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}
fn hash(bytes: &[u8]) -> String {
    format!("{:x}", Sha256::digest(bytes))
}

#[derive(Clone)]
struct Release {
    version: String,
    digest: String,
    size: usize,
}
fn parse_release(data: &[u8], current: &str) -> Result<Option<Release>, String> {
    let json: serde_json::Value = serde_json::from_slice(data).map_err(|e| e.to_string())?;
    let tag = json["tag_name"]
        .as_str()
        .and_then(|s| s.strip_prefix('v'))
        .ok_or("Некорректный тег релиза.")?;
    let latest = version(tag).ok_or("Некорректная версия релиза.")?;
    if latest <= version(current).ok_or("Некорректная версия DiskCare.")? {
        return Ok(None);
    }
    if json["draft"].as_bool() != Some(false) || json["prerelease"].as_bool() != Some(false) {
        return Err("Неподдерживаемый тип релиза.".into());
    }
    let asset = json["assets"]
        .as_array()
        .and_then(|a| a.iter().find(|a| a["name"] == "DiskCare.exe"))
        .ok_or("В релизе отсутствует DiskCare.exe.")?;
    let expected = format!("https://github.com/{REPO}/releases/download/v{tag}/DiskCare.exe");
    if asset["browser_download_url"].as_str() != Some(expected.as_str()) {
        return Err("Недопустимый адрес файла.".into());
    }
    let digest = asset["digest"]
        .as_str()
        .and_then(|s| s.strip_prefix("sha256:"))
        .filter(|s| valid_hash(s))
        .ok_or("GitHub не предоставил SHA-256 файла.")?;
    let size = asset["size"]
        .as_u64()
        .and_then(|n| usize::try_from(n).ok())
        .filter(|n| *n >= 1024 && *n <= MAX_EXE)
        .ok_or("Недопустимый размер файла.")?;
    Ok(Some(Release {
        version: tag.into(),
        digest: digest.to_ascii_lowercase(),
        size,
    }))
}
fn latest_with(
    mut fetch: impl FnMut(&str) -> Result<Vec<u8>, RequestError>,
    current: &str,
) -> Result<Option<Release>, String> {
    match fetch(&format!("/repos/{REPO}/releases/latest")) {
        Ok(data) => parse_release(&data, current),
        Err(RequestError::Status(404)) => {
            // Some proxies cache a 404 for /latest. The release list is an independent endpoint.
            let data = fetch(&format!("/repos/{REPO}/releases?per_page=30&page=1"))?;
            let releases: Vec<serde_json::Value> =
                serde_json::from_slice(&data).map_err(|e| e.to_string())?;
            let latest = releases
                .iter()
                .filter(|r| r["draft"] == false && r["prerelease"] == false)
                .filter_map(|r| {
                    let tag = r["tag_name"].as_str()?.strip_prefix('v')?;
                    Some((version(tag)?, r))
                })
                .max_by_key(|(v, _)| *v)
                .map(|(_, r)| r)
                .ok_or("Публичный стабильный релиз DiskCare не найден.")?;
            parse_release(
                &serde_json::to_vec(latest).map_err(|e| e.to_string())?,
                current,
            )
        }
        Err(e) => Err(e.into()),
    }
}
fn check() -> Result<Option<Release>, String> {
    latest_with(|path| get("api.github.com", path, 2 * 1024 * 1024), VERSION)
}
fn download(release: &Release) -> Result<PathBuf, String> {
    let data = get(
        "github.com",
        &format!(
            "/{REPO}/releases/download/v{}/DiskCare.exe",
            release.version
        ),
        release.size,
    )?;
    if data.len() != release.size || hash(&data) != release.digest || !data.starts_with(b"MZ") {
        return Err("Проверка размера, SHA-256 или формата EXE не пройдена.".into());
    }
    let dir = std::env::var_os("LOCALAPPDATA")
        .map(PathBuf::from)
        .ok_or("Не найдена LOCALAPPDATA.")?
        .join("DiskCare")
        .join("Updates");
    let path = dir.join(format!("DiskCare-{}.exe", release.version));
    config_file::write(&path, &data)?;
    Ok(path)
}

enum ResultMessage {
    Checked(Result<Option<Release>, String>),
    Downloaded(Release, Result<PathBuf, String>),
}
#[derive(Default)]
enum State {
    #[default]
    Idle,
    Busy(&'static str),
    Current,
    Available(Release),
    Ready(Release, PathBuf),
    Error(String),
}
#[derive(Default)]
pub(super) struct Updater {
    context: egui::Context,
    state: State,
    rx: Option<Receiver<ResultMessage>>,
    last_check: Option<Instant>,
}
impl Updater {
    pub(super) fn new(context: &egui::Context) -> Self {
        Self {
            context: context.clone(),
            ..Self::default()
        }
    }

    fn check(&mut self) {
        let (tx, rx) = ui_events::channel(&self.context);
        self.rx = Some(rx);
        self.state = State::Busy("Проверка обновлений…");
        self.last_check = Some(Instant::now());
        thread::spawn(move || {
            let _ = tx.send(ResultMessage::Checked(check()));
        });
    }
    fn download(&mut self, release: Release) {
        let (tx, rx) = ui_events::channel(&self.context);
        self.rx = Some(rx);
        self.state = State::Busy("Загрузка и проверка…");
        thread::spawn(move || {
            let result = download(&release);
            let _ = tx.send(ResultMessage::Downloaded(release, result));
        });
    }
    pub(super) fn poll(&mut self, ctx: &egui::Context, auto: bool, can_restart: bool) {
        if let Some(rx) = &self.rx {
            match rx.try_recv() {
                Ok(message) => {
                    self.state = match message {
                        ResultMessage::Checked(Ok(Some(r))) => State::Available(r),
                        ResultMessage::Checked(Ok(None)) => State::Current,
                        ResultMessage::Checked(Err(e)) => State::Error(e),
                        ResultMessage::Downloaded(r, Ok(p)) => State::Ready(r, p),
                        ResultMessage::Downloaded(_, Err(e)) => State::Error(e),
                    };
                    self.rx = None;
                    ctx.request_repaint();
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.rx = None;
                    self.state = State::Error("Фоновая операция завершилась с ошибкой.".into());
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        if !auto || matches!(self.state, State::Busy(_)) {
            return;
        }
        if let State::Available(r) = &self.state {
            self.download(r.clone());
            ctx.request_repaint();
        } else if let State::Ready(r, p) = &self.state {
            if can_restart {
                match start_install(r, p) {
                    Ok(()) => {
                        self.state = State::Busy("Установка обновления…");
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    Err(e) => self.state = State::Error(e),
                }
            } else {
                ctx.request_repaint_after(Duration::from_millis(250));
            }
        } else if self.rx.is_none() {
            let elapsed = self
                .last_check
                .map(|t| t.elapsed())
                .unwrap_or(CHECK_INTERVAL);
            if elapsed >= CHECK_INTERVAL {
                self.check();
                ctx.request_repaint();
            } else {
                ctx.request_repaint_after(CHECK_INTERVAL - elapsed);
            }
        }
    }
    pub(super) fn ui(&mut self, ui: &mut egui::Ui, ctx: &egui::Context, idle: bool) {
        panel(ui, |ui| {
            ui.label(heading("Обновления DiskCare", 23.0));
            muted(ui, "Источник · GitHub Releases");
            let mut check_clicked = false;
            let mut download_clicked = false;
            let mut install = None;
            match &self.state {
                State::Idle => muted(ui, "Проверка ещё не выполнялась."),
                State::Busy(s) => {
                    ui.horizontal(|ui| {
                        ui.spinner();
                        ui.label(*s);
                    });
                }
                State::Current => {
                    ui.label(RichText::new("Установлена актуальная версия.").color(c_accent()));
                }
                State::Available(r) => {
                    muted(
                        ui,
                        &format!("Доступна версия {} · {}", r.version, size(r.size as u64)),
                    );
                    download_clicked = primary(ui, "Скачать обновление", true);
                }
                State::Ready(r, p) => {
                    muted(
                        ui,
                        &format!("Версия {} скачана и проверена по SHA-256.", r.version),
                    );
                    if primary(ui, "Установить и перезапустить", idle) {
                        install = Some((r.clone(), p.clone()));
                    }
                }
                State::Error(e) => {
                    ui.label(RichText::new(format!("Ошибка · {e}")).color(c_red()));
                }
            }
            if secondary(ui, "Проверить обновления", self.rx.is_none()) {
                check_clicked = true;
            }
            if check_clicked {
                self.check();
            }
            if download_clicked {
                if let State::Available(r) = &self.state {
                    self.download(r.clone());
                }
            }
            if let Some((r, p)) = install {
                match start_install(&r, &p) {
                    Ok(()) => {
                        self.state = State::Busy("Установка обновления…");
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    Err(e) => self.state = State::Error(e),
                }
            }
        });
    }
}

fn start_install(r: &Release, staged: &Path) -> Result<(), String> {
    let bytes = fs::read(staged).map_err(|e| e.to_string())?;
    if hash(&bytes) != r.digest {
        return Err("Файл обновления изменился.".into());
    }
    let target = std::env::current_exe().map_err(|e| e.to_string())?;
    Command::new(staged)
        .arg("--apply-update")
        .arg(target)
        .arg(std::process::id().to_string())
        .arg(&r.digest)
        .spawn()
        .map_err(|e| e.to_string())?;
    Ok(())
}
fn apply_update(args: &[String]) -> Result<(), String> {
    if args.len() != 4 || !valid_hash(&args[3]) {
        return Err("Некорректные параметры обновления.".into());
    }
    let target = PathBuf::from(&args[1]);
    let pid: u32 = args[2].parse().map_err(|_| "Некорректный PID.")?;
    let me = std::env::current_exe().map_err(|e| e.to_string())?;
    let name = target
        .file_name()
        .and_then(|s| s.to_str())
        .unwrap_or_default()
        .to_ascii_lowercase();
    if !target.is_absolute()
        || !name.starts_with("diskcare")
        || !name.ends_with(".exe")
        || target == me
    {
        return Err("Недопустимый путь установки.".into());
    }
    if hash(&fs::read(&me).map_err(|e| e.to_string())?) != args[3].to_ascii_lowercase() {
        return Err("SHA-256 обновления изменился.".into());
    }
    unsafe {
        let process = OpenProcess(PROCESS_SYNCHRONIZE, 0, pid);
        if process.is_null() {
            if std::io::Error::last_os_error().raw_os_error() != Some(87) {
                return Err(error());
            }
        } else {
            let result = WaitForSingleObject(process, 60000);
            CloseHandle(process);
            if result != WAIT_OBJECT_0 {
                return Err("DiskCare не завершился вовремя.".into());
            }
        }
    }
    let stamp = std::time::SystemTime::now()
        .duration_since(std::time::UNIX_EPOCH)
        .map_err(|e| e.to_string())?
        .as_secs();
    let backup = target.with_extension(format!("exe.backup-{stamp}"));
    let temp = target.with_extension(format!("exe.new-{stamp}"));
    if backup.exists() || temp.exists() {
        return Err("Временный файл уже существует.".into());
    }
    fs::copy(&me, &temp).map_err(|e| e.to_string())?;
    if let Err(e) = fs::rename(&target, &backup) {
        let _ = fs::remove_file(&temp);
        return Err(e.to_string());
    }
    if let Err(e) = fs::rename(&temp, &target) {
        let _ = fs::rename(&backup, &target);
        let _ = fs::remove_file(&temp);
        return Err(e.to_string());
    }
    if let Err(e) = Command::new(&target).spawn() {
        let _ = fs::remove_file(&target);
        let _ = fs::rename(&backup, &target);
        return Err(e.to_string());
    }
    Ok(())
}
pub(super) fn handle_update_mode() -> bool {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) != Some("--apply-update") {
        return false;
    }
    if let Err(e) = apply_update(&args) {
        if let Some(dir) = std::env::var_os("LOCALAPPDATA") {
            let _ = config_file::write(
                &PathBuf::from(dir).join("DiskCare/Updates/install-error.txt"),
                e.as_bytes(),
            );
        }
        unsafe {
            windows_sys::Win32::UI::WindowsAndMessaging::MessageBoxW(
                std::ptr::null_mut(),
                disks::wide(format!("Не удалось установить обновление DiskCare.\n{e}")).as_ptr(),
                disks::wide("DiskCare").as_ptr(),
                windows_sys::Win32::UI::WindowsAndMessaging::MB_OK
                    | windows_sys::Win32::UI::WindowsAndMessaging::MB_ICONERROR,
            );
        }
    }
    true
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn versions_and_hashes_are_strict() {
        assert!(version("2.30.0") > version("2.9.9"));
        for bad in ["v2.0.0", "2.0", "2.0.0-beta", "../2.0.0", "2.0.0.1"] {
            assert!(version(bad).is_none());
        }
        assert!(valid_hash(&hash(b"test")));
        assert!(!valid_hash("abc"));
    }
    #[test]
    fn rejects_untrusted_release_urls() {
        let json = serde_json::json!({"tag_name":"v999.0.0","draft":false,"prerelease":false,
            "assets":[{"name":"DiskCare.exe","browser_download_url":"https://evil.example/DiskCare.exe",
            "digest":format!("sha256:{}", hash(b"x")), "size":4096}]});
        assert!(parse_release(json.to_string().as_bytes(), VERSION).is_err());
    }
    #[test]
    fn falls_back_to_published_releases_on_404() {
        let releases = serde_json::json!([
            {"tag_name":"v99.0.0","draft":true,"prerelease":false},
            {"tag_name":"v3.0.0","draft":false,"prerelease":false,
             "assets":[{"name":"DiskCare.exe",
             "browser_download_url":"https://github.com/Mextrim/DiskCare/releases/download/v3.0.0/DiskCare.exe",
             "digest":format!("sha256:{}", hash(b"test")),"size":4096}]}
        ]);
        let mut calls = 0;
        let result = latest_with(
            |path| {
                calls += 1;
                if path.ends_with("/latest") {
                    Err(RequestError::Status(404))
                } else {
                    Ok(serde_json::to_vec(&releases).unwrap())
                }
            },
            "2.29.1",
        )
        .unwrap()
        .unwrap();
        assert_eq!(calls, 2);
        assert_eq!(result.version, "3.0.0");
    }
    #[test]
    fn does_not_hide_other_http_errors() {
        let mut calls = 0;
        assert!(latest_with(
            |_| {
                calls += 1;
                Err(RequestError::Status(403))
            },
            VERSION,
        )
        .is_err());
        assert_eq!(calls, 1);
    }
    #[test]
    #[ignore = "Downloads the latest GitHub release to LOCALAPPDATA"]
    fn github_download_verifies_release() {
        let data = get(
            "api.github.com",
            &format!("/repos/{REPO}/releases/latest"),
            2 * 1024 * 1024,
        )
        .unwrap();
        let release = parse_release(&data, "0.0.0").unwrap().unwrap();
        let path = download(&release).unwrap();
        assert_eq!(hash(&fs::read(path).unwrap()), release.digest);
    }
}
