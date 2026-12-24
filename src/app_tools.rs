use super::*;
use std::{os::windows::process::CommandExt, path::PathBuf, process::Command, ptr};
use windows_sys::Win32::UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL};

const INVENTORY: &str = r#"
$ErrorActionPreference='Stop'
[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false)
$apps = New-Object 'System.Collections.Generic.List[object]'
Get-AppxPackage | ForEach-Object {
  $p = $_
  $apps.Add(@{name=$p.Name; id=$p.PackageFullName; kind='appx'; size=0;
    protected=([bool]$p.NonRemovable -or [bool]$p.IsFramework -or [bool]$p.IsResourcePackage)})
}
$paths = @('HKCU:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*',
 'HKLM:\Software\Microsoft\Windows\CurrentVersion\Uninstall\*',
 'HKLM:\Software\WOW6432Node\Microsoft\Windows\CurrentVersion\Uninstall\*')
foreach ($path in $paths) {
  Get-ItemProperty $path -ErrorAction SilentlyContinue | Where-Object {
    $_.DisplayName -and $_.SystemComponent -ne 1 -and -not $_.ParentKeyName
  } | ForEach-Object {
    $kind = 'desktop'
    if ($_.WindowsInstaller -eq 1) { $kind = 'msi' }
    $apps.Add(@{name=[string]$_.DisplayName; id=[string]$_.PSChildName;
      kind=$kind; size=([long]$_.EstimatedSize * 1024); protected=$false;
      uninstall=[string]$_.UninstallString})
  }
}
ConvertTo-Json -InputObject @{apps=@($apps.ToArray())} -Depth 5 -Compress
"#;

const REMOVE_APPX: &str = r#"
$ErrorActionPreference='Stop'
[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false)
$p = @(Get-AppxPackage | Where-Object { $_.PackageFullName -ceq $env:DISKCARE_PACKAGE })
if ($p.Count -ne 1 -or $p[0].NonRemovable -or $p[0].IsFramework -or $p[0].IsResourcePackage) {
  throw 'Package is missing or protected.'
}
Remove-AppxPackage -Package $p[0].PackageFullName -ErrorAction Stop
"#;

const SECURITY: &str = r#"
$ErrorActionPreference='Stop'
[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false)
$s=Get-MpComputerStatus
ConvertTo-Json -InputObject @{enabled=$s.AntivirusEnabled; realtime=$s.RealTimeProtectionEnabled;
 tamper=$s.IsTamperProtected; mode=[string]$s.AMRunningMode} -Compress
"#;

// Fixed scripts only. Windows enforces elevation and tamper protection.
const PAUSE: &str = r#"
$ErrorActionPreference='Stop'
$mutex = New-Object System.Threading.Mutex($false, 'Local\DiskCareDefenderPause')
$held = $false
try {
  $held = $mutex.WaitOne(0)
  if (-not $held) { throw 'A pause is already active.' }
  if (-not (Get-MpComputerStatus).RealTimeProtectionEnabled) { throw 'Real-time protection is already off or unavailable.' }
  try {
    Set-MpPreference -DisableRealtimeMonitoring $true
    if ((Get-MpComputerStatus).RealTimeProtectionEnabled) { throw 'Windows did not allow the change.' }
    Start-Sleep -Seconds 600
  } finally {
    Set-MpPreference -DisableRealtimeMonitoring $false
  }
} finally {
  if ($held) { $mutex.ReleaseMutex() }
  $mutex.Dispose()
}
"#;
const RESUME: &str = r#"
$ErrorActionPreference='Stop'
Set-MpPreference -DisableRealtimeMonitoring $false
if (-not (Get-MpComputerStatus).RealTimeProtectionEnabled) { throw 'Windows did not enable real-time protection.' }
"#;

fn system_dir() -> Result<PathBuf, String> {
    std::env::var_os("SystemRoot")
        .map(PathBuf::from)
        .map(|p| p.join("System32"))
        .ok_or_else(|| "Не найдена папка Windows.".into())
}
fn powershell(script: &str, package: Option<&str>) -> Result<String, String> {
    run_powershell(script, package.map(|v| ("DISKCARE_PACKAGE", v)))
}
pub(super) fn powershell_value(script: &str, value: Option<&str>) -> Result<String, String> {
    run_powershell(script, value.map(|v| ("DISKCARE_STARTUP", v)))
}
fn run_powershell(script: &str, value: Option<(&str, &str)>) -> Result<String, String> {
    let exe = system_dir()?.join("WindowsPowerShell/v1.0/powershell.exe");
    let mut command = Command::new(exe);
    command
        .args([
            "-NoLogo",
            "-NoProfile",
            "-NonInteractive",
            "-Command",
            script,
        ])
        .creation_flags(0x08000000);
    if let Some((key, value)) = value {
        command.env(key, value);
    }
    let out = command.output().map_err(|e| e.to_string())?;
    if !out.status.success() {
        return Err(String::from_utf8_lossy(&out.stderr)
            .trim()
            .chars()
            .take(700)
            .collect());
    }
    Ok(String::from_utf8_lossy(&out.stdout)
        .trim_start_matches('\u{feff}')
        .trim()
        .to_owned())
}
pub(super) fn message(text: &str) {
    unsafe {
        windows_sys::Win32::UI::WindowsAndMessaging::MessageBoxW(
            ptr::null_mut(),
            disks::wide(text).as_ptr(),
            disks::wide("DiskCare").as_ptr(),
            windows_sys::Win32::UI::WindowsAndMessaging::MB_OK
                | windows_sys::Win32::UI::WindowsAndMessaging::MB_ICONERROR,
        );
    }
}
fn shell(verb: &str, path: &str, args: &str) -> Result<(), String> {
    let result = unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            disks::wide(verb).as_ptr(),
            disks::wide(path).as_ptr(),
            disks::wide(args).as_ptr(),
            ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    if result as isize <= 32 {
        Err("Запуск отменён или не удался.".into())
    } else {
        Ok(())
    }
}
fn admin_mode(mode: &str) -> Result<(), String> {
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    shell("runas", &exe.to_string_lossy(), mode)
}
pub(super) fn handle_admin_mode() -> bool {
    let script = match std::env::args().nth(1).as_deref() {
        Some("--defender-pause") => PAUSE,
        Some("--defender-resume") => RESUME,
        _ => return false,
    };
    if !disks::elevated() {
        message("Нужны права администратора.");
        return true;
    }
    if let Err(e) = powershell(script, None) {
        message(&format!("Windows не выполнила изменение защиты. Проверьте состояние в «Безопасность Windows».\n{e}"));
    }
    true
}

fn package_id(s: &str) -> bool {
    !s.is_empty()
        && s.len() < 256
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"._-".contains(&c))
}
fn product_code(s: &str) -> bool {
    let b = s.as_bytes();
    b.len() == 38
        && b[0] == b'{'
        && b[37] == b'}'
        && (1..37).all(|i| {
            if [9, 14, 19, 24].contains(&i) {
                b[i] == b'-'
            } else {
                b[i].is_ascii_hexdigit()
            }
        })
}
fn desktop_uninstaller(s: &str) -> Option<(PathBuf, String)> {
    let s = s.trim();
    let (exe, args) = if let Some(rest) = s.strip_prefix('"') {
        let end = rest.find('"')?;
        (&rest[..end], rest[end + 1..].trim_start())
    } else {
        let end = s.find(char::is_whitespace).unwrap_or(s.len());
        (&s[..end], s[end..].trim_start())
    };
    let path = PathBuf::from(exe);
    if !path.is_absolute()
        || exe.starts_with(r"\\")
        || !path
            .extension()
            .is_some_and(|e| e.eq_ignore_ascii_case("exe"))
        || !path.is_file()
    {
        return None;
    }
    let canonical = std::fs::canonicalize(&path).ok()?;
    let name = canonical.file_name()?.to_str()?.to_ascii_lowercase();
    if [
        "cmd.exe",
        "powershell.exe",
        "pwsh.exe",
        "wscript.exe",
        "cscript.exe",
        "mshta.exe",
        "rundll32.exe",
        "regsvr32.exe",
        "msiexec.exe",
        "installutil.exe",
    ]
    .contains(&name.as_str())
    {
        return None;
    }
    let windows = std::fs::canonicalize(std::env::var_os("SystemRoot")?).ok()?;
    if canonical
        .to_string_lossy()
        .to_lowercase()
        .starts_with(&windows.to_string_lossy().to_lowercase())
    {
        return None;
    }
    Some((path, args.to_owned()))
}
fn protected_name(name: &str) -> bool {
    let n = name.to_ascii_lowercase();
    [
        "microsoft.windows.shell",
        "microsoft.windows.startmenu",
        "microsoft.windows.search",
        "microsoft.windows.cloudexperience",
        "microsoft.windows.contentdelivery",
        "microsoft.windows.shellexperience",
        "microsoft.windowsstore",
        "microsoft.storepurchaseapp",
        "microsoft.desktopappinstaller",
        "microsoft.sechealthui",
        "microsoft.windows.sechealthui",
        "microsoft.aad.brokerplugin",
        "microsoft.accountscontrol",
        "microsoft.windowscommunicationsapps",
        "microsoft.vclibs",
        "microsoft.ui.xaml",
        "microsoft.net.native",
        "microsoft.windowsappruntime",
    ]
    .iter()
    .any(|prefix| n.starts_with(prefix))
}
#[derive(Clone)]
struct AppEntry {
    name: String,
    id: String,
    kind: String,
    bytes: u64,
    protected: bool,
    uninstall: Option<(PathBuf, String)>,
}
#[derive(Default)]
struct Inventory {
    apps: Vec<AppEntry>,
    startup: Vec<startup::Entry>,
    startup_error: Option<String>,
}
fn parse_inventory(s: &str) -> Result<Inventory, String> {
    let v: serde_json::Value = serde_json::from_str(s).map_err(|e| e.to_string())?;
    let text = |v: &serde_json::Value, k: &str| v[k].as_str().unwrap_or_default().to_owned();
    let mut apps = Vec::new();
    for a in v["apps"]
        .as_array()
        .ok_or("Некорректный список приложений.")?
    {
        let name = text(a, "name");
        let kind = text(a, "kind");
        let protected =
            a["protected"].as_bool().unwrap_or(true) || (kind == "appx" && protected_name(&name));
        let uninstall = if kind == "desktop" {
            desktop_uninstaller(&text(a, "uninstall"))
        } else {
            None
        };
        if !name.is_empty() {
            apps.push(AppEntry {
                name,
                id: text(a, "id"),
                kind,
                bytes: a["size"].as_u64().unwrap_or(0),
                protected,
                uninstall,
            });
        }
    }
    apps.sort_by_key(|a| a.name.to_lowercase());
    Ok(Inventory {
        apps,
        ..Default::default()
    })
}
fn security_status() -> Result<String, String> {
    let v: serde_json::Value =
        serde_json::from_str(&powershell(SECURITY, None)?).map_err(|e| e.to_string())?;
    let state = match v["realtime"].as_bool() {
        Some(true) => "Защита в реальном времени включена",
        Some(false) => "Защита в реальном времени выключена",
        None => "Состояние неизвестно",
    };
    let tamper = match v["tamper"].as_bool() {
        Some(true) => " · Защита от подделки включена",
        Some(false) => " · Защита от подделки выключена",
        None => "",
    };
    Ok(format!("{state}{tamper}"))
}

enum ResultMessage {
    Inventory(Result<Inventory, String>),
    Security(Result<String, String>),
    Removed(Result<(), String>),
    StartupList(Result<Vec<startup::Entry>, String>),
    StartupChanged(Result<(), String>, Result<Vec<startup::Entry>, String>),
}
#[derive(Clone, Copy, Default, PartialEq, Eq)]
enum Section {
    #[default]
    Apps,
    Security,
    Startup,
}
#[derive(Default)]
pub(super) struct Tools {
    context: egui::Context,
    inventory: Inventory,
    security: String,
    section: Section,
    query: String,
    show_protected: bool,
    started: bool,
    rx: Option<Receiver<ResultMessage>>,
    note: String,
    confirm: Option<AppEntry>,
    confirm_pause: bool,
    confirm_startup: Option<startup::Entry>,
    startup_note: String,
    security_refresh: Option<std::time::Instant>,
    pause_expiry: Option<std::time::Instant>,
}
impl Tools {
    pub(super) fn new(context: &egui::Context) -> Self {
        Self {
            context: context.clone(),
            ..Self::default()
        }
    }

    pub(super) fn busy(&self) -> bool {
        self.rx.is_some()
    }
    pub(super) fn has_confirmation(&self) -> bool {
        self.confirm.is_some() || self.confirm_pause || self.confirm_startup.is_some()
    }
    fn scan(&mut self) {
        if self.busy() {
            return;
        }
        let (tx, rx) = ui_events::channel(&self.context);
        self.rx = Some(rx);
        self.started = true;
        self.note = "Чтение списка приложений…".into();
        thread::spawn(move || {
            let result = powershell(INVENTORY, None)
                .and_then(|s| parse_inventory(&s))
                .map(|mut i| {
                    match startup::list() {
                        Ok(entries) => i.startup = entries,
                        Err(e) => i.startup_error = Some(e),
                    }
                    i
                });
            let _ = tx.send(ResultMessage::Inventory(result));
        });
    }
    fn security(&mut self) {
        if self.busy() {
            return;
        }
        let (tx, rx) = ui_events::channel(&self.context);
        self.rx = Some(rx);
        self.security = "Проверка…".into();
        thread::spawn(move || {
            let _ = tx.send(ResultMessage::Security(security_status()));
        });
    }
    fn refresh_startup(&mut self) {
        if self.busy() {
            return;
        }
        let (tx, rx) = ui_events::channel(&self.context);
        self.rx = Some(rx);
        self.startup_note = "Чтение автозагрузки…".into();
        thread::spawn(move || {
            let _ = tx.send(ResultMessage::StartupList(startup::list()));
        });
    }
    fn change_startup(&mut self, entry: startup::Entry) {
        if self.busy() {
            return;
        }
        let (tx, rx) = ui_events::channel(&self.context);
        self.rx = Some(rx);
        self.startup_note = "Изменение автозагрузки…".into();
        thread::spawn(move || {
            let result = startup::change(&entry);
            let _ = tx.send(ResultMessage::StartupChanged(result, startup::list()));
        });
    }
    pub(super) fn poll(&mut self, ctx: &egui::Context) {
        if let Some(rx) = &self.rx {
            match rx.try_recv() {
                Ok(msg) => {
                    self.rx = None;
                    match msg {
                        ResultMessage::Inventory(Ok(i)) => {
                            self.note = format!("Найдено приложений · {}", i.apps.len());
                            self.inventory = i;
                        }
                        ResultMessage::Inventory(Err(e)) => {
                            self.note = format!("Ошибка списка · {e}")
                        }
                        ResultMessage::Security(Ok(s)) => self.security = s,
                        ResultMessage::Security(Err(e)) => {
                            self.security = format!("Defender недоступен · {e}")
                        }
                        ResultMessage::Removed(Ok(())) => {
                            self.note = "Приложение удалено.".into();
                            self.scan();
                        }
                        ResultMessage::Removed(Err(e)) => {
                            self.note = format!("Удаление не выполнено · {e}")
                        }
                        ResultMessage::StartupList(result) => self.set_startup_list(result),
                        ResultMessage::StartupChanged(result, list) => {
                            let note = match result {
                                Ok(()) => "Автозагрузка изменена.".to_owned(),
                                Err(e) => format!("Изменение не выполнено · {e}"),
                            };
                            self.set_startup_list(list);
                            self.startup_note = match &self.inventory.startup_error {
                                Some(e) => format!("{note} Ошибка обновления списка · {e}"),
                                None => note,
                            };
                        }
                    }
                    ctx.request_repaint();
                }
                Err(mpsc::TryRecvError::Disconnected) => {
                    self.rx = None;
                    self.note = "Фоновая операция завершилась с ошибкой.".into();
                }
                Err(mpsc::TryRecvError::Empty) => {}
            }
        }
        let now = std::time::Instant::now();
        if self.pause_expiry.is_some_and(|t| t <= now) {
            self.pause_expiry = None;
            self.security_refresh = Some(now);
        }
        if let Some(at) = self.security_refresh {
            if at <= now && !self.busy() {
                self.security_refresh = None;
                self.security();
            } else {
                ctx.request_repaint_after(
                    at.saturating_duration_since(now)
                        .max(Duration::from_millis(150)),
                );
            }
        }
        if let Some(at) = self.pause_expiry {
            ctx.request_repaint_after(
                at.saturating_duration_since(now)
                    .max(Duration::from_millis(150)),
            );
        }
    }
    fn set_startup_list(&mut self, result: Result<Vec<startup::Entry>, String>) {
        match result {
            Ok(entries) => {
                self.inventory.startup = entries;
                self.inventory.startup_error = None;
                self.startup_note = "Список автозагрузки обновлён.".into();
            }
            Err(e) => {
                self.inventory.startup_error = Some(e.clone());
                self.startup_note = format!("Ошибка списка · {e}");
            }
        }
    }
    fn defender_request(&mut self, pause: bool) {
        let mode = if pause {
            "--defender-pause"
        } else {
            "--defender-resume"
        };
        match admin_mode(mode) {
            Ok(()) => {
                self.note = "Запрос отправлен. Проверьте состояние защиты.".into();
                let now = std::time::Instant::now();
                self.security_refresh = Some(now + Duration::from_secs(5));
                self.pause_expiry = pause.then_some(now + Duration::from_secs(610));
            }
            Err(e) => self.note = e,
        }
    }
    fn remove(&mut self, app: AppEntry) {
        if self.busy() || app.protected {
            return;
        }
        if app.kind == "appx" && package_id(&app.id) && !protected_name(&app.name) {
            let (tx, rx) = ui_events::channel(&self.context);
            self.rx = Some(rx);
            self.note = format!("Удаление · {}", app.name);
            thread::spawn(move || {
                let result = powershell(REMOVE_APPX, Some(&app.id)).map(|_| ());
                let _ = tx.send(ResultMessage::Removed(result));
            });
        } else if app.kind == "msi" && product_code(&app.id) {
            let result = system_dir().and_then(|p| {
                Command::new(p.join("msiexec.exe"))
                    .args(["/x", &app.id])
                    .spawn()
                    .map(|_| ())
                    .map_err(|e| e.to_string())
            });
            self.note = match result {
                Ok(()) => "Открыт мастер удаления. После завершения обновите список.".into(),
                Err(e) => e,
            };
        } else if let Some((exe, args)) = app.uninstall {
            let result =
                if desktop_uninstaller(&format!("\"{}\" {}", exe.display(), args)).is_some() {
                    shell("open", &exe.to_string_lossy(), &args)
                } else {
                    Err("Файл удаления больше недоступен.".into())
                };
            self.note = match result {
                Ok(()) => {
                    "Открыт деинсталлятор приложения. После завершения обновите список.".into()
                }
                Err(e) => e,
            };
        } else {
            self.note = shell("open", "ms-settings:appsfeatures", "")
                .err()
                .unwrap_or_else(|| "Откройте нужное приложение в параметрах Windows.".into());
        }
    }
    fn export(&mut self) {
        let apps: Vec<_> = self
            .inventory
            .apps
            .iter()
            .map(|a| {
                serde_json::json!({
                    "name":a.name,"type":a.kind,"size_bytes":a.bytes,"protected":a.protected
                })
            })
            .collect();
        let result = (|| {
            let root = std::env::var_os("LOCALAPPDATA")
                .map(PathBuf::from)
                .ok_or("Нет LOCALAPPDATA.")?;
            let stamp = std::time::SystemTime::now()
                .duration_since(std::time::UNIX_EPOCH)
                .map_err(|e| e.to_string())?
                .as_secs();
            let path = root
                .join("DiskCare/Reports")
                .join(format!("apps-{stamp}.json"));
            config_file::write(
                &path,
                serde_json::to_string_pretty(&apps)
                    .map_err(|e| e.to_string())?
                    .as_bytes(),
            )?;
            Ok::<_, String>(path)
        })();
        self.note = match result {
            Ok(p) => format!("Отчёт сохранён · {}", p.display()),
            Err(e) => format!("Ошибка экспорта · {e}"),
        };
    }
    pub(super) fn page(&mut self, ui: &mut egui::Ui, ctx: &egui::Context) {
        if !self.started {
            self.scan();
        }
        if self.section == Section::Security && self.security.is_empty() && !self.busy() {
            self.security();
        }
        ui.label(heading("Приложения и защита", 32.0));
        muted(
            ui,
            "Установленные программы, автозагрузка и состояние безопасности.",
        );
        ui.add_space(12.0);
        ui.horizontal_wrapped(|ui| {
            for (s, n) in [
                (Section::Apps, "Приложения"),
                (Section::Security, "Защита"),
                (Section::Startup, "Автозагрузка"),
            ] {
                let clicked = if self.section == s {
                    primary(ui, n, true)
                } else {
                    secondary(ui, n, true)
                };
                if clicked {
                    self.section = s;
                    if s == Section::Security && self.security.is_empty() {
                        self.security();
                    }
                }
            }
        });
        ui.add_space(12.0);
        match self.section {
            Section::Apps => {
                ui.horizontal_wrapped(|ui| {
                    ui.add(
                        egui::TextEdit::singleline(&mut self.query)
                            .hint_text("Поиск приложения…")
                            .desired_width(230.0),
                    );
                    ui.checkbox(&mut self.show_protected, "Защищённые");
                    if secondary(ui, "Обновить", !self.busy()) {
                        self.scan();
                    }
                    if secondary(ui, "Экспорт", !self.busy() && self.started) {
                        self.export();
                    }
                });
                muted(ui, &self.note);
                let q = self.query.to_lowercase();
                let entries: Vec<_> = self
                    .inventory
                    .apps
                    .iter()
                    .filter(|a| {
                        (self.show_protected || !a.protected) && a.name.to_lowercase().contains(&q)
                    })
                    .cloned()
                    .collect();
                for a in entries {
                    panel(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(&a.name).strong().color(c_text()));
                            let kind = match a.kind.as_str() {
                                "appx" => "Store / Appx",
                                "msi" => "MSI",
                                _ => "Desktop",
                            };
                            ui.label(
                                RichText::new(if a.protected {
                                    "Защищено"
                                } else {
                                    kind
                                })
                                .color(c_muted()),
                            );
                            if a.bytes > 0 {
                                ui.label(RichText::new(size(a.bytes)).color(c_muted()));
                            }
                            let label = if (a.kind == "desktop" && a.uninstall.is_none())
                                || (a.kind == "msi" && !product_code(&a.id))
                            {
                                "Параметры Windows"
                            } else {
                                "Удалить"
                            };
                            if secondary(ui, label, !a.protected && !self.busy()) {
                                if label == "Параметры Windows" {
                                    self.remove(a.clone());
                                } else {
                                    self.confirm = Some(a.clone());
                                }
                            }
                        });
                    });
                    ui.add_space(4.0);
                }
            }
            Section::Security => {
                panel(ui, |ui| {
                    ui.label(heading("Microsoft Defender", 23.0));
                    muted(
                        ui,
                        if self.security.is_empty() {
                            "Состояние ещё не проверено."
                        } else {
                            &self.security
                        },
                    );
                    muted(ui, "Пауза касается защиты в реальном времени Defender на 10 минут. Windows может запретить изменение политикой или защитой от подделки.");
                    ui.horizontal_wrapped(|ui| {
                        if secondary(ui, "Проверить состояние", !self.busy()) {
                            self.security();
                        }
                        if secondary(ui, "Пауза на 10 минут", !self.busy()) {
                            self.confirm_pause = true;
                        }
                        if secondary(ui, "Включить защиту", !self.busy()) {
                            self.defender_request(false);
                        }
                        if secondary(ui, "Безопасность Windows", true) {
                            if let Err(e) = shell("open", "windowsdefender:", "") {
                                self.note = e;
                            }
                        }
                    });
                    muted(ui, &self.note);
                });
            }
            Section::Startup => {
                muted(
                    ui,
                    "Записи Run и папок автозагрузки. Отключённые записи сохраняются для восстановления.",
                );
                ui.horizontal_wrapped(|ui| {
                    if secondary(ui, "Обновить список", !self.busy()) {
                        self.refresh_startup();
                    }
                    if secondary(ui, "Параметры Windows", true) {
                        if let Err(e) = shell("open", "ms-settings:startupapps", "") {
                            self.startup_note = e;
                        }
                    }
                });
                if let Some(e) = &self.inventory.startup_error {
                    ui.label(RichText::new(format!("Ошибка автозагрузки · {e}")).color(c_red()));
                }
                if !self.startup_note.is_empty() {
                    muted(ui, &self.startup_note);
                }
                let entries = self.inventory.startup.clone();
                if entries.is_empty() && !self.busy() && self.inventory.startup_error.is_none() {
                    muted(ui, "Записи автозагрузки не найдены.");
                }
                for s in entries {
                    panel(ui, |ui| {
                        ui.horizontal_wrapped(|ui| {
                            ui.label(RichText::new(&s.name).strong().color(c_text()));
                            ui.label(
                                RichText::new(if s.enabled {
                                    "Включено"
                                } else {
                                    "Отключено"
                                })
                                .color(if s.enabled {
                                    c_accent()
                                } else {
                                    c_muted()
                                }),
                            );
                            if secondary(
                                ui,
                                if s.enabled {
                                    "Отключить"
                                } else {
                                    "Включить"
                                },
                                !self.busy(),
                            ) {
                                self.confirm_startup = Some(s.clone());
                            }
                        });
                        muted(ui, s.source());
                        ui.add(
                            egui::Label::new(RichText::new(&s.command).color(c_muted())).truncate(),
                        );
                    });
                    ui.add_space(4.0);
                }
            }
        }
        if let Some(a) = self.confirm.clone() {
            egui::Modal::new(egui::Id::new("remove-app")).show(ctx, |ui| {
                ui.set_min_width(360.0);
                ui.label(heading("Удалить приложение?", 22.0));
                muted(ui, &a.name);
                muted(
                    ui,
                    "Данные приложения могут быть удалены. Для MSI откроется мастер Windows.",
                );
                ui.horizontal(|ui| {
                    if primary(ui, "Удалить", true) {
                        self.confirm = None;
                        self.remove(a);
                    }
                    if secondary(ui, "Отмена", true) {
                        self.confirm = None;
                    }
                });
            });
        }
        if let Some(entry) = self.confirm_startup.clone() {
            egui::Modal::new(egui::Id::new("change-startup")).show(ctx, |ui| {
                ui.set_min_width(360.0);
                ui.label(heading(if entry.enabled { "Отключить автозагрузку?" } else { "Включить автозагрузку?" }, 22.0));
                muted(ui, &entry.name);
                muted(ui, entry.source());
                muted(ui, if entry.enabled {
                    "Запись будет перемещена в резерв DiskCare. Программу можно включить обратно здесь."
                } else {
                    "Запись будет возвращена в автозагрузку Windows."
                });
                if entry.needs_admin() {
                    ui.label(RichText::new("Потребуются права администратора.").color(c_warn()));
                }
                ui.horizontal(|ui| {
                    if primary(ui, if entry.enabled { "Отключить" } else { "Включить" }, true) {
                        self.confirm_startup = None;
                        self.change_startup(entry.clone());
                    }
                    if secondary(ui, "Отмена", true) {
                        self.confirm_startup = None;
                    }
                });
            });
        }
        if self.confirm_pause {
            egui::Modal::new(egui::Id::new("pause-defender")).show(ctx, |ui| {
                ui.set_min_width(360.0);
                ui.label(heading("Приостановить защиту?", 22.0));
                muted(ui, "В течение паузы новые файлы могут остаться без проверки. DiskCare попытается включить защиту через 10 минут. Потребуется подтверждение UAC.");
                ui.horizontal(|ui| {
                    if primary(ui,"Пауза на 10 минут",true) {
                        self.confirm_pause = false;
                        self.defender_request(true);
                    }
                    if secondary(ui,"Отмена",true) { self.confirm_pause = false; }
                });
            });
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Reads the local Windows application inventory"]
    fn windows_inventory_read_only() {
        let inventory = powershell(INVENTORY, None)
            .and_then(|s| parse_inventory(&s))
            .unwrap();
        assert!(!inventory.apps.is_empty());
        println!(
            "{} applications, {} startup entries",
            inventory.apps.len(),
            inventory.startup.len()
        );
        println!("Defender status available: {}", security_status().is_ok());
    }
    #[test]
    fn identifiers_and_protected_apps() {
        assert!(package_id("Microsoft.Example_1.0_x64__abc"));
        assert!(!package_id("x;Remove-Item"));
        assert!(product_code("{12345678-1234-1234-1234-123456789abc}"));
        assert!(!product_code("{12345678-1234-1234-1234-123456789ab!}"));
        assert!(protected_name("Microsoft.WindowsStore"));
        assert!(!protected_name("Microsoft.WindowsCalculator"));
    }
    #[test]
    fn inventory_handles_empty_and_protected() {
        let i = parse_inventory(r#"{"apps":[{"name":"Microsoft.WindowsStore","id":"abc","kind":"appx","size":0,"protected":false}],"startup":[]}"#).unwrap();
        assert!(i.apps[0].protected);
        assert!(parse_inventory(r#"{"apps":[],"startup":[]}"#)
            .unwrap()
            .apps
            .is_empty());
    }
}
