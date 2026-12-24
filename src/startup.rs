use super::*;
use std::fmt::Write as _;
use windows_sys::Win32::{
    Foundation::{CloseHandle, WAIT_OBJECT_0},
    System::Threading::{GetExitCodeProcess, WaitForSingleObject, INFINITE},
    UI::{
        Shell::{ShellExecuteExW, SEE_MASK_NOCLOSEPROCESS, SHELLEXECUTEINFOW},
        WindowsAndMessaging::SW_SHOWNORMAL,
    },
};

// Only these locations are managed. RunOnce, services and scheduled tasks are excluded.
const COMMON: &str = r#"
$ErrorActionPreference='Stop'
[Console]::OutputEncoding = New-Object System.Text.UTF8Encoding($false)
$runPath='Software\Microsoft\Windows\CurrentVersion\Run'
function Token([string]$s) {
  $sha=[Security.Cryptography.SHA256]::Create()
  try { return ([BitConverter]::ToString($sha.ComputeHash([Text.Encoding]::UTF8.GetBytes($s)))).Replace('-','').ToLowerInvariant() }
  finally { $sha.Dispose() }
}
function RegistryBase([string]$scope) {
  switch ($scope) {
    'user' { return [Microsoft.Win32.RegistryKey]::OpenBaseKey([Microsoft.Win32.RegistryHive]::CurrentUser,[Microsoft.Win32.RegistryView]::Registry64) }
    'machine64' { return [Microsoft.Win32.RegistryKey]::OpenBaseKey([Microsoft.Win32.RegistryHive]::LocalMachine,[Microsoft.Win32.RegistryView]::Registry64) }
    'machine32' { return [Microsoft.Win32.RegistryKey]::OpenBaseKey([Microsoft.Win32.RegistryHive]::LocalMachine,[Microsoft.Win32.RegistryView]::Registry32) }
    default { throw 'Unknown registry scope.' }
  }
}
function BackupPath([string]$scope) { return 'Software\DiskCare\DisabledStartup\' + $scope }
function ReadValue($key, [string]$name) {
  if ($null -eq $key -or $key.GetValueNames() -cnotcontains $name) { return $null }
  $kind=$key.GetValueKind($name)
  if ($kind -ne [Microsoft.Win32.RegistryValueKind]::String -and $kind -ne [Microsoft.Win32.RegistryValueKind]::ExpandString) { return $null }
  $value=[string]$key.GetValue($name,$null,[Microsoft.Win32.RegistryValueOptions]::DoNotExpandEnvironmentNames)
  return @{kind=$kind; value=$value; token=(Token ($kind.ToString()+[char]0+$value))}
}
function StartupFolder([string]$scope) {
  if ($scope -eq 'folder-user') { $folder=[Environment]::GetFolderPath([Environment+SpecialFolder]::Startup) }
  elseif ($scope -eq 'folder-machine') { $folder=[Environment]::GetFolderPath([Environment+SpecialFolder]::CommonStartup) }
  else { throw 'Unknown folder scope.' }
  if ([string]::IsNullOrWhiteSpace($folder)) { throw 'Startup folder unavailable.' }
  $disabled=Join-Path ([IO.Directory]::GetParent($folder).FullName) 'DiskCare Disabled Startup'
  return @{active=$folder; disabled=$disabled}
}
function SafeFolder([string]$path) {
  if (Test-Path -LiteralPath $path) {
    $item=Get-Item -LiteralPath $path -Force
    if (-not $item.PSIsContainer -or ($item.Attributes -band [IO.FileAttributes]::ReparsePoint)) { throw 'Unsafe startup folder.' }
  }
}
function SafeFile([string]$path) {
  if (-not (Test-Path -LiteralPath $path -PathType Leaf)) { return $null }
  $item=Get-Item -LiteralPath $path -Force
  if ($item.Attributes -band [IO.FileAttributes]::ReparsePoint) { throw 'Reparse points are not supported.' }
  return @{token=(Token ([string]$item.Length + ':' + [string]$item.LastWriteTimeUtc.Ticks)); item=$item}
}
function AllowedFile([string]$name) {
  return $name -and $name -ne '.' -and $name -ne '..' -and
    $name.IndexOfAny([IO.Path]::GetInvalidFileNameChars()) -lt 0 -and
    [IO.Path]::GetExtension($name).ToLowerInvariant() -in @('.lnk','.exe','.bat','.cmd','.url')
}
"#;

const LIST: &str = r#"
$items=New-Object 'System.Collections.Generic.List[object]'
foreach ($scope in @('user','machine64','machine32')) {
  $base=RegistryBase $scope
  try {
    foreach ($enabled in @($true,$false)) {
      $path=if ($enabled) { $runPath } else { BackupPath $scope }
      $key=$base.OpenSubKey($path)
      if ($null -eq $key) { continue }
      try {
        foreach ($name in $key.GetValueNames()) {
          if (-not $name -or $name.Length -gt 512) { continue }
          $v=ReadValue $key $name
          if ($null -ne $v) { $items.Add(@{name=$name; scope=$scope; enabled=$enabled; command=$v.value; token=$v.token}) }
        }
      } finally { $key.Dispose() }
    }
  } finally { $base.Dispose() }
}
foreach ($scope in @('folder-user','folder-machine')) {
  $folders=StartupFolder $scope
  foreach ($enabled in @($true,$false)) {
    $path=if ($enabled) { $folders.active } else { $folders.disabled }
    SafeFolder $path
    if (-not (Test-Path -LiteralPath $path -PathType Container)) { continue }
    foreach ($file in Get-ChildItem -LiteralPath $path -File -Force) {
      if (-not (AllowedFile $file.Name) -or ($file.Attributes -band [IO.FileAttributes]::ReparsePoint)) { continue }
      $v=SafeFile $file.FullName
      $items.Add(@{name=$file.Name; scope=$scope; enabled=$enabled;
        command=(Join-Path $folders.active $file.Name); token=$v.token})
    }
  }
}
ConvertTo-Json -InputObject @($items.ToArray()) -Depth 4 -Compress
"#;

const CHANGE: &str = r#"
$request=ConvertFrom-Json $env:DISKCARE_STARTUP
$scope=[string]$request.scope
$name=[string]$request.name
$expected=[string]$request.token
$enable=[bool]$request.enable
if (-not $name -or $name.Length -gt 512 -or $expected -notmatch '^[0-9a-f]{64}$') { throw 'Invalid request.' }
if ($scope -in @('user','machine64','machine32')) {
  $base=RegistryBase $scope
  try {
    $sourcePath=if ($enable) { BackupPath $scope } else { $runPath }
    $destPath=if ($enable) { $runPath } else { BackupPath $scope }
    $source=$base.OpenSubKey($sourcePath,$true)
    if ($null -eq $source) { throw 'Source entry no longer exists.' }
    try {
      $v=ReadValue $source $name
      if ($null -eq $v -or $v.token -cne $expected) { throw 'Source entry changed. Refresh the list.' }
      $dest=$base.CreateSubKey($destPath)
      try {
        if ($dest.GetValueNames() -ccontains $name) { throw 'Destination entry already exists. Nothing was changed.' }
        $dest.SetValue($name,$v.value,$v.kind)
        $copy=ReadValue $dest $name
        $again=ReadValue $source $name
        if ($null -eq $copy -or $copy.token -cne $expected -or $null -eq $again -or $again.token -cne $expected) {
          throw 'Verification failed. The backup was retained.'
        }
        $source.DeleteValue($name,$true)
      } finally { $dest.Dispose() }
    } finally { $source.Dispose() }
  } finally { $base.Dispose() }
} elseif ($scope -in @('folder-user','folder-machine')) {
  if (-not (AllowedFile $name)) { throw 'Invalid startup file name.' }
  $folders=StartupFolder $scope
  SafeFolder $folders.active
  SafeFolder $folders.disabled
  $sourceDir=if ($enable) { $folders.disabled } else { $folders.active }
  $destDir=if ($enable) { $folders.active } else { $folders.disabled }
  $source=Join-Path $sourceDir $name
  $dest=Join-Path $destDir $name
  $v=SafeFile $source
  if ($null -eq $v -or $v.token -cne $expected) { throw 'Source file changed. Refresh the list.' }
  if (Test-Path -LiteralPath $dest) { throw 'Destination file already exists.' }
  [IO.Directory]::CreateDirectory($destDir) | Out-Null
  SafeFolder $destDir
  [IO.File]::Move($source,$dest)
} else { throw 'Unknown startup scope.' }
"#;

#[derive(Clone, Copy, PartialEq, Eq)]
enum Scope {
    User,
    Machine64,
    Machine32,
    FolderUser,
    FolderMachine,
}
impl Scope {
    fn parse(s: &str) -> Option<Self> {
        Some(match s {
            "user" => Self::User,
            "machine64" => Self::Machine64,
            "machine32" => Self::Machine32,
            "folder-user" => Self::FolderUser,
            "folder-machine" => Self::FolderMachine,
            _ => return None,
        })
    }
    fn id(self) -> &'static str {
        match self {
            Self::User => "user",
            Self::Machine64 => "machine64",
            Self::Machine32 => "machine32",
            Self::FolderUser => "folder-user",
            Self::FolderMachine => "folder-machine",
        }
    }
    fn label(self) -> &'static str {
        match self {
            Self::User => "Текущий пользователь · реестр",
            Self::Machine64 => "Все пользователи · реестр 64 бит",
            Self::Machine32 => "Все пользователи · реестр 32 бит",
            Self::FolderUser => "Текущий пользователь · папка",
            Self::FolderMachine => "Все пользователи · папка",
        }
    }
    fn machine(self) -> bool {
        matches!(
            self,
            Self::Machine64 | Self::Machine32 | Self::FolderMachine
        )
    }
}

#[derive(Clone)]
pub(super) struct Entry {
    pub name: String,
    pub command: String,
    pub enabled: bool,
    scope: Scope,
    token: String,
}
impl Entry {
    pub fn source(&self) -> &'static str {
        self.scope.label()
    }
    pub fn needs_admin(&self) -> bool {
        self.scope.machine()
    }
}
fn valid_token(s: &str) -> bool {
    s.len() == 64 && s.bytes().all(|b| b.is_ascii_hexdigit())
}
pub(super) fn list() -> Result<Vec<Entry>, String> {
    let json = app_tools::powershell_value(&format!("{COMMON}\n{LIST}"), None)?;
    let values: Vec<serde_json::Value> = serde_json::from_str(&json).map_err(|e| e.to_string())?;
    let mut entries = Vec::new();
    for v in values {
        let Some(scope) = v["scope"].as_str().and_then(Scope::parse) else {
            continue;
        };
        let Some(token) = v["token"].as_str().filter(|s| valid_token(s)) else {
            continue;
        };
        let Some(name) = v["name"]
            .as_str()
            .filter(|s| !s.is_empty() && s.len() <= 2048)
        else {
            continue;
        };
        let Some(enabled) = v["enabled"].as_bool() else {
            continue;
        };
        entries.push(Entry {
            name: name.into(),
            command: v["command"].as_str().unwrap_or_default().into(),
            enabled,
            scope,
            token: token.into(),
        });
    }
    entries.sort_by_key(|e| (e.name.to_lowercase(), !e.enabled, e.scope.id()));
    Ok(entries)
}
fn payload(scope: Scope, name: &str, token: &str, enable: bool) -> String {
    serde_json::json!({"scope":scope.id(),"name":name,"token":token,"enable":enable}).to_string()
}
fn direct(scope: Scope, name: &str, token: &str, enable: bool) -> Result<(), String> {
    let data = payload(scope, name, token, enable);
    app_tools::powershell_value(&format!("{COMMON}\n{CHANGE}"), Some(&data)).map(|_| ())
}
fn hex_name(name: &str) -> String {
    let mut result = String::new();
    for b in name.as_bytes() {
        let _ = write!(result, "{b:02x}");
    }
    result
}
fn decode_name(s: &str) -> Option<String> {
    if s.is_empty() || s.len() > 4096 || !s.len().is_multiple_of(2) || !s.is_ascii() {
        return None;
    }
    let bytes: Option<Vec<_>> = (0..s.len())
        .step_by(2)
        .map(|i| u8::from_str_radix(&s[i..i + 2], 16).ok())
        .collect();
    String::from_utf8(bytes?)
        .ok()
        .filter(|n| !n.is_empty() && !n.contains('\0'))
}
pub(super) fn change(entry: &Entry) -> Result<(), String> {
    let enable = !entry.enabled;
    if !entry.scope.machine() || disks::elevated() {
        return direct(entry.scope, &entry.name, &entry.token, enable);
    }
    let exe = std::env::current_exe().map_err(|e| e.to_string())?;
    let args = format!(
        "--startup-change {} {} {} {}",
        entry.scope.id(),
        if enable { "enable" } else { "disable" },
        hex_name(&entry.name),
        entry.token
    );
    unsafe {
        let mut info: SHELLEXECUTEINFOW = std::mem::zeroed();
        let verb = disks::wide("runas");
        let file = disks::wide(&exe);
        let params = disks::wide(args);
        info.cbSize = std::mem::size_of::<SHELLEXECUTEINFOW>() as u32;
        info.fMask = SEE_MASK_NOCLOSEPROCESS;
        info.lpVerb = verb.as_ptr();
        info.lpFile = file.as_ptr();
        info.lpParameters = params.as_ptr();
        info.nShow = SW_SHOWNORMAL;
        if ShellExecuteExW(&mut info) == 0 || info.hProcess.is_null() {
            return Err("Запрос прав администратора отменён или не выполнен.".into());
        }
        let wait = WaitForSingleObject(info.hProcess, INFINITE);
        let mut code = 1;
        let ok = GetExitCodeProcess(info.hProcess, &mut code);
        CloseHandle(info.hProcess);
        if wait != WAIT_OBJECT_0 || ok == 0 || code != 0 {
            return Err("Изменение не выполнено. Обновите список и проверьте права.".into());
        }
    }
    Ok(())
}
pub(super) fn handle_mode() -> bool {
    let args: Vec<_> = std::env::args().skip(1).collect();
    if args.first().map(String::as_str) != Some("--startup-change") {
        return false;
    }
    let result = (|| {
        if args.len() != 5 || !disks::elevated() {
            return Err("Нужны права администратора.".into());
        }
        let scope = Scope::parse(&args[1])
            .filter(|s| s.machine())
            .ok_or("Недопустимый источник.")?;
        let enable = match args[2].as_str() {
            "enable" => true,
            "disable" => false,
            _ => return Err("Недопустимое действие.".into()),
        };
        let name = decode_name(&args[3]).ok_or("Недопустимое имя.")?;
        if !valid_token(&args[4]) {
            return Err("Недопустимая проверочная метка.".into());
        }
        direct(scope, &name, &args[4], enable)
    })();
    match result {
        Ok(()) => std::process::exit(0),
        Err(e) => {
            app_tools::message(&format!("Не удалось изменить автозагрузку.\n{e}"));
            std::process::exit(1);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Reads the local startup inventory"]
    fn reads_windows_startup() {
        let entries = list().unwrap();
        assert!(entries.iter().all(|e| valid_token(&e.token)));
    }

    #[test]
    #[ignore = "Creates and removes an isolated HKCU test key"]
    fn registry_disable_restore_round_trip() {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = format!(
            r"Software\DiskCare\StartupTest-{}-{stamp}",
            std::process::id()
        );
        let common = COMMON
            .replace(
                r"Software\Microsoft\Windows\CurrentVersion\Run",
                &format!(r"{root}\Run"),
            )
            .replace(
                r"Software\DiskCare\DisabledStartup\",
                &format!(r"{root}\Backup\"),
            );
        let run = |script: &str, data: Option<&str>| app_tools::powershell_value(script, data);
        let result = (|| -> Result<(), String> {
            run(
                r#"$b=[Microsoft.Win32.RegistryKey]::OpenBaseKey('CurrentUser','Registry64')
                try { $k=$b.CreateSubKey($env:DISKCARE_STARTUP+'\Run')
                  try { $k.SetValue('Example','%LOCALAPPDATA%\Sample.exe',[Microsoft.Win32.RegistryValueKind]::ExpandString) }
                  finally { $k.Dispose() }
                } finally { $b.Dispose() }"#,
                Some(&root),
            )?;
            let token = run(
                &format!(
                    r#"{common}
                $b=RegistryBase 'user'; $k=$b.OpenSubKey($runPath)
                try {{ (ReadValue $k 'Example').token }} finally {{ $k.Dispose(); $b.Dispose() }}"#
                ),
                None,
            )?;
            if !valid_token(&token) {
                return Err("Invalid fixture token".into());
            }
            let change = format!("{common}\n{CHANGE}");
            let disable = payload(Scope::User, "Example", &token, false);
            run(&change, Some(&disable))?;
            if run(&change, Some(&disable)).is_ok() {
                return Err("Repeated disable succeeded".into());
            }
            let enable = payload(Scope::User, "Example", &token, true);
            run(&change, Some(&enable))?;
            run(
                &format!(
                    r#"{common}
                $b=RegistryBase 'user'; $k=$b.OpenSubKey($runPath); $backup=$b.OpenSubKey((BackupPath 'user'))
                try {{
                  if ((ReadValue $k 'Example').token -cne '{token}' -or $backup.GetValueNames() -contains 'Example') {{ throw 'Round trip failed.' }}
                }} finally {{ $k.Dispose(); $backup.Dispose(); $b.Dispose() }}"#
                ),
                None,
            )?;
            Ok(())
        })();
        let cleanup = run(
            r#"$b=[Microsoft.Win32.RegistryKey]::OpenBaseKey('CurrentUser','Registry64')
            try { $b.DeleteSubKeyTree($env:DISKCARE_STARTUP,$false) } finally { $b.Dispose() }"#,
            Some(&root),
        );
        result.unwrap();
        cleanup.unwrap();
    }
    #[test]
    #[ignore = "Creates and removes an isolated temporary startup folder"]
    fn folder_disable_restore_round_trip() {
        let stamp = std::time::SystemTime::now()
            .duration_since(std::time::UNIX_EPOCH)
            .unwrap()
            .as_nanos();
        let root = std::env::temp_dir().join(format!(
            "diskcare-startup-test-{}-{stamp}",
            std::process::id()
        ));
        std::fs::create_dir(&root).unwrap();
        let result = (|| -> Result<(), String> {
            let active = root.join("active");
            let disabled = root.join("disabled");
            std::fs::create_dir(&active).map_err(|e| e.to_string())?;
            let file = active.join("Example.lnk");
            std::fs::write(&file, b"fixture").map_err(|e| e.to_string())?;
            let escaped = root.to_string_lossy().replace('\'', "''");
            let common = format!(
                r#"{COMMON}
                function StartupFolder([string]$scope) {{
                  return @{{active=(Join-Path '{escaped}' 'active'); disabled=(Join-Path '{escaped}' 'disabled')}}
                }}"#
            );
            let token = app_tools::powershell_value(
                &format!(
                    r#"{common}
                    $folders=StartupFolder 'folder-user'
                    (SafeFile (Join-Path $folders.active 'Example.lnk')).token"#
                ),
                None,
            )?;
            if !valid_token(&token) {
                return Err("Invalid fixture token".into());
            }
            let change = format!("{common}\n{CHANGE}");
            let disable = payload(Scope::FolderUser, "Example.lnk", &token, false);
            app_tools::powershell_value(&change, Some(&disable))?;
            if file.exists() || !disabled.join("Example.lnk").exists() {
                return Err("File was not moved".into());
            }
            let enable = payload(Scope::FolderUser, "Example.lnk", &token, true);
            app_tools::powershell_value(&change, Some(&enable))?;
            if !file.exists() || disabled.join("Example.lnk").exists() {
                return Err("File was not restored".into());
            }
            Ok(())
        })();
        let cleanup = std::fs::remove_dir_all(&root);
        result.unwrap();
        cleanup.unwrap();
    }
    #[test]
    fn names_round_trip_without_command_line_quoting() {
        for name in ["Discord", "Программа с пробелами", "a\"b&c"] {
            assert_eq!(decode_name(&hex_name(name)).as_deref(), Some(name));
        }
        for bad in ["", "0", "zz", "00", "фф"] {
            assert!(decode_name(bad).is_none());
        }
        assert!(valid_token(&"a".repeat(64)));
        assert!(!valid_token("bad"));
    }
}
