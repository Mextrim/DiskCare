use std::sync::mpsc::Receiver;
use windows::{
    core::{Interface, BSTR},
    Win32::System::{
        Com::{
            CoCreateInstance, CoInitializeEx, CoUninitialize, CLSCTX_INPROC_SERVER,
            COINIT_MULTITHREADED,
        },
        UpdateAgent::*,
    },
};

#[derive(Clone)]
pub struct Driver {
    pub title: String,
    pub provider: String,
    pub model: String,
    pub license: Option<String>,
    pub blocked: Option<String>,
    pub downloaded: bool,
}

pub enum Command {
    Download {
        indices: Vec<usize>,
        accept_licenses: bool,
    },
    Install {
        indices: Vec<usize>,
        accept_licenses: bool,
    },
    Stop,
}

pub enum Message {
    Found(Vec<Driver>),
    Stage(String),
    Item(String, bool),
    Cached(usize),
    DownloadDone(usize),
    Done { reboot: bool, failed: bool },
    Error(String),
}

struct Apartment;
impl Drop for Apartment {
    fn drop(&mut self) {
        unsafe {
            CoUninitialize();
        }
    }
}
fn error(context: &str, e: windows::core::Error) -> String {
    format!("{context} (0x{:08X}): {}", e.code().0 as u32, e.message())
}
fn result<T>(r: windows::core::Result<T>, context: &str) -> Result<T, String> {
    r.map_err(|e| error(context, e))
}
fn string(s: windows::core::Result<BSTR>) -> String {
    s.map(|s| s.to_string()).unwrap_or_default()
}

unsafe fn search() -> Result<(IUpdateSession, Vec<IUpdate>, Vec<Driver>), String> {
    let session: IUpdateSession = result(
        CoCreateInstance(&UpdateSession, None, CLSCTX_INPROC_SERVER),
        "Не удалось открыть Windows Update",
    )?;
    result(
        session.SetClientApplicationID(&BSTR::from("DiskCare")),
        "Не удалось настроить поиск",
    )?;
    let searcher = result(session.CreateUpdateSearcher(), "Не удалось создать поиск")?;
    result(
        searcher.SetCanAutomaticallyUpgradeService(windows::Win32::Foundation::VARIANT_BOOL(0)),
        "Не удалось настроить поиск",
    )?;
    let found = result(
        searcher.Search(&BSTR::from(
            "IsInstalled=0 and IsHidden=0 and Type='Driver'",
        )),
        "Поиск драйверов не удался",
    )?;
    let code = result(found.ResultCode(), "Не удалось получить результат поиска")?;
    if code != orcSucceeded {
        return Err(format!(
            "Windows Update завершил поиск с кодом {}. Повторите поиск позже.",
            code.0
        ));
    }
    let updates = result(found.Updates(), "Не удалось получить список драйверов")?;
    let count = result(updates.Count(), "Не удалось прочитать список")?;
    let mut objects = Vec::new();
    let mut infos = Vec::new();
    for i in 0..count {
        let update = result(updates.get_Item(i), "Не удалось прочитать драйвер")?;
        if update.Type().map(|t| t != utDriver).unwrap_or(true) {
            continue;
        }
        let details = update.cast::<IWindowsDriverUpdate>().ok();
        let provider = details
            .as_ref()
            .map(|d| string(d.DriverProvider()))
            .unwrap_or_default();
        let model = details
            .as_ref()
            .map(|d| string(d.DriverModel()))
            .unwrap_or_default();
        let title = string(update.Title());
        let accepted = update.EulaAccepted().map(|v| v.0 != 0).unwrap_or(false);
        let license = if accepted {
            None
        } else {
            let text = string(update.EulaText());
            if text.trim().is_empty() {
                None
            } else {
                Some(text)
            }
        };
        let needs_input = update
            .InstallationBehavior()
            .and_then(|b| b.CanRequestUserInput())
            .map(|v| v.0 != 0)
            .unwrap_or(true);
        let needs_source = update.CanRequireSource().map(|v| v.0 != 0).unwrap_or(true);
        let blocked = if !accepted && license.is_none() {
            Some("Текст лицензии недоступен.".into())
        } else if needs_input || needs_source {
            Some("Пакету может потребоваться ручное вмешательство.".into())
        } else {
            None
        };
        infos.push(Driver {
            title,
            provider,
            model,
            license,
            blocked,
            downloaded: update.IsDownloaded().map(|v| v.0 != 0).unwrap_or(false),
        });
        objects.push(update);
    }
    Ok((session, objects, infos))
}

unsafe fn accept_license(update: &IUpdate, info: &Driver, accept: bool) -> Result<(), String> {
    if let Some(reason) = &info.blocked {
        return Err(reason.clone());
    }
    let accepted = result(update.EulaAccepted(), "Не удалось проверить лицензию")?.0 != 0;
    if !accepted {
        if !accept || info.license.is_none() {
            return Err("Лицензия не принята.".into());
        }
        result(update.AcceptEula(), "Не удалось принять лицензию")?;
    }
    Ok(())
}

unsafe fn collection_for(update: &IUpdate) -> Result<IUpdateCollection, String> {
    let collection: IUpdateCollection = result(
        CoCreateInstance(&UpdateCollection, None, CLSCTX_INPROC_SERVER),
        "Не удалось создать список пакетов",
    )?;
    result(collection.Add(update), "Не удалось добавить драйвер")?;
    Ok(collection)
}

unsafe fn download_one(
    session: &IUpdateSession,
    update: &IUpdate,
    info: &Driver,
    accept: bool,
) -> Result<(), String> {
    accept_license(update, info, accept)?;
    if result(update.IsDownloaded(), "Не удалось проверить загрузку")?.0 != 0
    {
        return Ok(());
    }
    let collection = collection_for(update)?;
    let downloader = result(
        session.CreateUpdateDownloader(),
        "Не удалось создать загрузчик",
    )?;
    result(
        downloader.SetUpdates(&collection),
        "Не удалось настроить загрузку",
    )?;
    let download = result(downloader.Download(), "Загрузка не удалась")?;
    let item = result(
        download.GetUpdateResult(0),
        "Не удалось получить результат загрузки",
    )?;
    if result(item.ResultCode(), "Не удалось проверить загрузку")? != orcSucceeded
        || result(update.IsDownloaded(), "Не удалось проверить файл")?.0 == 0
    {
        let hr = item.HResult().map(|v| v as u32).unwrap_or(0);
        return Err(format!("Загрузка не завершена (0x{hr:08X})."));
    }
    Ok(())
}

unsafe fn install_one(
    session: &IUpdateSession,
    update: &IUpdate,
    info: &Driver,
    accept: bool,
) -> Result<bool, String> {
    download_one(session, update, info, accept)?;
    let installer = result(
        session.CreateUpdateInstaller(),
        "Не удалось создать установщик",
    )?;
    if result(
        installer.RebootRequiredBeforeInstallation(),
        "Не удалось проверить перезагрузку",
    )?
    .0 != 0
    {
        return Err("Сначала перезагрузите компьютер.".into());
    }
    if result(installer.IsBusy(), "Не удалось проверить установщик")?.0 != 0
    {
        return Err("Установщик Windows занят. Повторите позже.".into());
    }
    let collection = collection_for(update)?;
    result(
        installer.SetAllowSourcePrompts(windows::Win32::Foundation::VARIANT_BOOL(0)),
        "Не удалось настроить установку",
    )?;
    result(
        installer.SetUpdates(&collection),
        "Не удалось настроить установку",
    )?;
    let installed = result(installer.Install(), "Установка не удалась")?;
    let item = result(
        installed.GetUpdateResult(0),
        "Не удалось получить результат установки",
    )?;
    if result(item.ResultCode(), "Не удалось проверить установку")? != orcSucceeded
    {
        let hr = item.HResult().map(|v| v as u32).unwrap_or(0);
        return Err(format!("Установка не завершена (0x{hr:08X})."));
    }
    Ok(result(item.RebootRequired(), "Не удалось проверить перезагрузку")?.0 != 0)
}

unsafe fn run(commands: Receiver<Command>, send: &mut impl FnMut(Message)) -> Result<(), String> {
    let (session, updates, infos) = search()?;
    send(Message::Found(infos.clone()));
    while let Ok(command) = commands.recv() {
        let (indices, accept_licenses, install) = match command {
            Command::Stop => break,
            Command::Download {
                indices,
                accept_licenses,
            } => (indices, accept_licenses, false),
            Command::Install {
                indices,
                accept_licenses,
            } => (indices, accept_licenses, true),
        };
        if !install {
            let mut failed = 0;
            for index in indices {
                let (Some(update), Some(info)) = (updates.get(index), infos.get(index)) else {
                    continue;
                };
                send(Message::Stage(format!("Загрузка · {}", info.title)));
                match download_one(&session, update, info, accept_licenses) {
                    Ok(()) => {
                        send(Message::Cached(index));
                        send(Message::Item(format!("Загружен · {}", info.title), true));
                    }
                    Err(e) => {
                        failed += 1;
                        send(Message::Item(format!("{} · {e}", info.title), false));
                    }
                }
            }
            send(Message::DownloadDone(failed));
            continue;
        }
        let mut reboot = false;
        let mut failed = false;
        for index in indices {
            let (Some(update), Some(info)) = (updates.get(index), infos.get(index)) else {
                continue;
            };
            send(Message::Stage(format!(
                "Загрузка и установка · {}",
                info.title
            )));
            match install_one(&session, update, info, accept_licenses) {
                Ok(restart) => {
                    send(Message::Item(format!("Установлен · {}", info.title), true));
                    if restart {
                        reboot = true;
                        break;
                    }
                }
                Err(e) => {
                    send(Message::Item(format!("{} · {e}", info.title), false));
                    failed = true;
                    break;
                }
            }
        }
        send(Message::Done { reboot, failed });
        break;
    }
    Ok(())
}

pub fn worker(commands: Receiver<Command>, mut send: impl FnMut(Message)) {
    unsafe {
        if let Err(e) = CoInitializeEx(None, COINIT_MULTITHREADED).ok() {
            send(Message::Error(error("Не удалось инициализировать COM", e)));
            return;
        }
        let _apartment = Apartment;
        if let Err(e) = run(commands, &mut send) {
            send(Message::Error(e));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore = "Requires access to the configured Windows Update source"]
    fn online_driver_search() {
        unsafe {
            CoInitializeEx(None, COINIT_MULTITHREADED).ok().unwrap();
            let _apartment = Apartment;
            let found = search().expect("Windows Update search failed");
            println!("Found {} driver updates", found.2.len());
        }
    }
}
