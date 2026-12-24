use crate::disks;
use serde_json::Value;
use std::{collections::HashSet, mem, ptr};
use windows_sys::Win32::{
    Devices::DeviceAndDriverInstallation::*,
    Foundation::{GetLastError, ERROR_NO_MORE_ITEMS, INVALID_HANDLE_VALUE},
    Networking::WinHttp::*,
    System::Registry::*,
    UI::{Shell::ShellExecuteW, WindowsAndMessaging::SW_SHOWNORMAL},
};

const NVIDIA_PAGE: &str = "/en-us/drivers/";
const REALTEK_PAGE: &str = "/Download/List?cate_id=584";
pub const MSI_BOARD: &str = "https://www.msi.com/Motherboard/MPG-X570-GAMING-PLUS/support#driver";
const AMD_SUPPORT: &str = "https://www.amd.com/en/support/download/drivers.html";

#[derive(Clone, Debug)]
pub struct Device {
    pub name: String,
    pub class: String,
    pub hardware: String,
    pub version: String,
}
#[derive(Clone)]
pub struct Offer {
    pub device: String,
    pub installed: String,
    pub source: String,
    pub status: String,
    pub url: String,
    pub package: Option<crate::vendor_packages::Package>,
}
pub struct Scan {
    pub board: String,
    pub offers: Vec<Offer>,
}

struct DeviceSet(HDEVINFO);
impl Drop for DeviceSet {
    fn drop(&mut self) {
        unsafe {
            SetupDiDestroyDeviceInfoList(self.0);
        }
    }
}
struct Internet(*mut std::ffi::c_void);
impl Drop for Internet {
    fn drop(&mut self) {
        unsafe {
            WinHttpCloseHandle(self.0);
        }
    }
}

fn property(set: HDEVINFO, dev: &SP_DEVINFO_DATA, prop: u32) -> String {
    let mut buffer = vec![0u16; 8192];
    let ok = unsafe {
        SetupDiGetDeviceRegistryPropertyW(
            set,
            dev,
            prop,
            ptr::null_mut(),
            buffer.as_mut_ptr() as _,
            (buffer.len() * 2) as u32,
            ptr::null_mut(),
        )
    };
    if ok == 0 {
        return String::new();
    }
    let end = buffer.iter().position(|&x| x == 0).unwrap_or(buffer.len());
    String::from_utf16_lossy(&buffer[..end])
}
fn driver_version(set: HDEVINFO, dev: &SP_DEVINFO_DATA) -> String {
    unsafe {
        let key = SetupDiOpenDevRegKey(set, dev, DICS_FLAG_GLOBAL, 0, DIREG_DRV, KEY_QUERY_VALUE);
        if ptr::eq(key, INVALID_HANDLE_VALUE as HKEY) {
            return String::new();
        }
        let mut buf = [0u16; 128];
        let mut bytes = (buf.len() * 2) as u32;
        let code = RegQueryValueExW(
            key,
            disks::wide("DriverVersion").as_ptr(),
            ptr::null(),
            ptr::null_mut(),
            buf.as_mut_ptr() as _,
            &mut bytes,
        );
        RegCloseKey(key);
        if code != 0 {
            return String::new();
        }
        let end = buf.iter().position(|&x| x == 0).unwrap_or(buf.len());
        String::from_utf16_lossy(&buf[..end])
    }
}
fn registry_string(key: &str, value: &str) -> String {
    let mut buf = [0u16; 512];
    let mut bytes = (buf.len() * 2) as u32;
    let code = unsafe {
        RegGetValueW(
            HKEY_LOCAL_MACHINE,
            disks::wide(key).as_ptr(),
            disks::wide(value).as_ptr(),
            RRF_RT_REG_SZ,
            ptr::null_mut(),
            buf.as_mut_ptr() as _,
            &mut bytes,
        )
    };
    if code != 0 {
        return String::new();
    }
    let end = buf.iter().position(|&x| x == 0).unwrap_or(buf.len());
    String::from_utf16_lossy(&buf[..end])
}
fn inventory() -> Result<Vec<Device>, String> {
    unsafe {
        let raw = SetupDiGetClassDevsW(
            ptr::null(),
            ptr::null(),
            ptr::null_mut(),
            DIGCF_PRESENT | DIGCF_ALLCLASSES,
        );
        if raw == INVALID_HANDLE_VALUE as HDEVINFO {
            return Err(std::io::Error::last_os_error().to_string());
        }
        let set = DeviceSet(raw);
        let mut devices = Vec::new();
        let mut seen = HashSet::new();
        for i in 0..10000 {
            let mut dev: SP_DEVINFO_DATA = mem::zeroed();
            dev.cbSize = mem::size_of::<SP_DEVINFO_DATA>() as u32;
            if SetupDiEnumDeviceInfo(set.0, i, &mut dev) == 0 {
                if GetLastError() == ERROR_NO_MORE_ITEMS {
                    break;
                }
                return Err(std::io::Error::last_os_error().to_string());
            }
            let hardware = property(set.0, &dev, SPDRP_HARDWAREID).to_ascii_uppercase();
            if !(hardware.starts_with("PCI\\")
                || hardware.starts_with("USB\\VID_")
                || hardware.starts_with("HDAUDIO\\"))
            {
                continue;
            }
            if !seen.insert(hardware.clone()) {
                continue;
            }
            let mut name = property(set.0, &dev, SPDRP_FRIENDLYNAME);
            if name.is_empty() {
                name = property(set.0, &dev, SPDRP_DEVICEDESC);
            }
            if name.is_empty() {
                name = hardware.clone();
            }
            devices.push(Device {
                name,
                hardware,
                class: property(set.0, &dev, SPDRP_CLASS),
                version: driver_version(set.0, &dev),
            });
        }
        Ok(devices)
    }
}

// Only fixed HTTPS hosts are used. Redirects and certificate exceptions are disabled.
fn get(host: &str, path: &str) -> Result<String, String> {
    if !matches!(
        host,
        "www.nvidia.com" | "gfwsl.geforce.com" | "www.realtek.com"
    ) || !path.starts_with('/')
    {
        return Err("Недопустимый адрес источника.".into());
    }
    unsafe {
        let agent = disks::wide(concat!("DiskCare/", env!("CARGO_PKG_VERSION")));
        let session = WinHttpOpen(
            agent.as_ptr(),
            WINHTTP_ACCESS_TYPE_AUTOMATIC_PROXY,
            ptr::null(),
            ptr::null(),
            0,
        );
        if session.is_null() {
            return Err(std::io::Error::last_os_error().to_string());
        }
        let session = Internet(session);
        WinHttpSetTimeouts(session.0, 10000, 10000, 15000, 20000);
        let conn = WinHttpConnect(session.0, disks::wide(host).as_ptr(), 443, 0);
        if conn.is_null() {
            return Err(std::io::Error::last_os_error().to_string());
        }
        let conn = Internet(conn);
        let req = WinHttpOpenRequest(
            conn.0,
            disks::wide("GET").as_ptr(),
            disks::wide(path).as_ptr(),
            ptr::null(),
            ptr::null(),
            ptr::null(),
            WINHTTP_FLAG_SECURE,
        );
        if req.is_null() {
            return Err(std::io::Error::last_os_error().to_string());
        }
        let req = Internet(req);
        let policy = WINHTTP_OPTION_REDIRECT_POLICY_NEVER;
        if WinHttpSetOption(
            req.0,
            WINHTTP_OPTION_REDIRECT_POLICY,
            &policy as *const _ as _,
            mem::size_of_val(&policy) as u32,
        ) == 0
            || WinHttpSendRequest(req.0, ptr::null(), 0, ptr::null(), 0, 0, 0) == 0
            || WinHttpReceiveResponse(req.0, ptr::null_mut()) == 0
        {
            return Err(std::io::Error::last_os_error().to_string());
        }
        let mut status = 0u32;
        let mut size = mem::size_of_val(&status) as u32;
        if WinHttpQueryHeaders(
            req.0,
            WINHTTP_QUERY_STATUS_CODE | WINHTTP_QUERY_FLAG_NUMBER,
            ptr::null(),
            &mut status as *mut _ as _,
            &mut size,
            ptr::null_mut(),
        ) == 0
            || status != 200
        {
            return Err(format!("Источник ответил HTTP {status}."));
        }
        let mut data = Vec::new();
        let mut chunk = [0u8; 16384];
        loop {
            let mut n = 0;
            if WinHttpReadData(req.0, chunk.as_mut_ptr() as _, chunk.len() as u32, &mut n) == 0 {
                return Err(std::io::Error::last_os_error().to_string());
            }
            if n == 0 {
                break;
            }
            data.extend_from_slice(&chunk[..n as usize]);
            if data.len() > 3_000_000 {
                return Err("Ответ источника слишком большой.".into());
            }
        }
        String::from_utf8(data).map_err(|_| "Не удалось прочитать ответ источника.".into())
    }
}

fn between<'a>(s: &'a str, start: &str, end: &str) -> Option<&'a str> {
    s.split_once(start)?.1.split_once(end).map(|p| p.0)
}
fn nvidia_product(html: &str, name: &str) -> Option<(u32, u32)> {
    let names = between(html, "var nvProducts = ", ";")?;
    let names: Vec<String> = serde_json::from_str(names).ok()?;
    let wanted = name.strip_prefix("NVIDIA ").unwrap_or(name);
    let index = names.iter().position(|n| {
        n.rsplit(" | ")
            .next()
            .is_some_and(|p| p.eq_ignore_ascii_case(wanted))
    })?;
    let raw = between(html, "var nvProductsJson = [", "];")?;
    let items = raw
        .trim()
        .strip_prefix('\'')?
        .strip_suffix('\'')?
        .split("','");
    let item: Value = serde_json::from_str(items.into_iter().nth(index)?).ok()?;
    Some((
        item["pst"].as_str()?.parse().ok()?,
        item["d2"].as_str()?.parse().ok()?,
    ))
}
fn nvidia_version(s: &str) -> Option<(u32, u32)> {
    let mut p = s.split('.');
    let _ = p.next()?.parse::<u32>().ok()?;
    let _ = p.next()?.parse::<u32>().ok()?;
    let third = p.next()?.parse::<u32>().ok()?;
    let fourth = p.next()?.parse::<u32>().ok()?;
    let n = (third % 10) * 10000 + fourth;
    Some((n / 100, n % 100))
}
fn nvidia_offer(
    device: &Device,
    build: u32,
) -> Result<(String, String, Option<crate::vendor_packages::Package>), String> {
    let html = get("www.nvidia.com", NVIDIA_PAGE)?;
    let (series, product) =
        nvidia_product(&html, &device.name).ok_or("Модель не найдена в каталоге NVIDIA.")?;
    let os = if build >= 22000 { 135 } else { 57 };
    let path = format!("/services_toolkit/services/com/nvidia/services/AjaxDriverService.php?func=DriverManualLookup&psid={series}&pfid={product}&osID={os}&languageCode=1033&beta=0&isWHQL=1&dltype=grd&dch=1&upCRD=0&qnf=0&ctk=0&sort1=1&numberOfResults=5");
    let json: Value = serde_json::from_str(&get("gfwsl.geforce.com", &path)?)
        .map_err(|_| "Не удалось прочитать ответ NVIDIA.")?;
    let wanted = device
        .name
        .strip_prefix("NVIDIA ")
        .unwrap_or(&device.name)
        .replace(' ', "%20");
    let os_name = if build >= 22000 {
        "Windows%2011"
    } else {
        "Windows%2010%2064-bit"
    };
    let list = json["IDS"]
        .as_array()
        .ok_or("NVIDIA не вернула список пакетов.")?;
    for row in list {
        let d = &row["downloadInfo"];
        let is = |k: &str, v: &str| d[k].as_str() == Some(v);
        let supports_os = d["OSList"]
            .as_array()
            .is_some_and(|a| a.iter().any(|o| o["OSName"].as_str() == Some(os_name)));
        let supports_gpu = d["series"].as_array().is_some_and(|a| {
            a.iter().any(|s| {
                s["products"].as_array().is_some_and(|p| {
                    p.iter().any(|v| {
                        v["productName"].as_str().is_some_and(|n| {
                            n.strip_prefix("NVIDIA%20")
                                .unwrap_or(n)
                                .eq_ignore_ascii_case(&wanted)
                        })
                    })
                })
            })
        });
        if !is("IsWHQL", "1")
            || !is("IsBeta", "0")
            || !is("Is64Bit", "1")
            || !supports_os
            || !supports_gpu
        {
            continue;
        }
        let version = d["Version"].as_str().ok_or("Нет версии NVIDIA.")?;
        let id = d["ID"]
            .as_str()
            .filter(|s| s.chars().all(|c| c.is_ascii_digit()))
            .ok_or("Нет ссылки NVIDIA.")?;
        let mut v = version.split('.').filter_map(|s| s.parse::<u32>().ok());
        if let (Some(a), Some(b)) = (v.next(), v.next()) {
            let status = match nvidia_version(&device.version) {
                Some(installed) if (a, b) > installed => {
                    format!("Доступна более новая версия {version} · WHQL")
                }
                Some(installed) if (a, b) == installed => {
                    format!("Версия {version} уже установлена · доступна переустановка")
                }
                Some(_) => format!("Предложение {version} · старее установленной"),
                None => format!("Предложение {version} · WHQL"),
            };
            let installed = nvidia_version(&device.version);
            let compatible_version = installed.is_some_and(|v| (a, b) >= v);
            let package = d["DownloadURL"]
                .as_str()
                .map(|url| crate::vendor_packages::Package {
                    version: version.into(),
                    url: url.into(),
                    id: id.into(),
                    reinstall: installed == Some((a, b)),
                })
                .filter(|p| compatible_version && crate::vendor_packages::valid_package(p));
            return Ok((
                status,
                format!("https://www.nvidia.com/en-us/drivers/details/{id}/"),
                package,
            ));
        }
    }
    Err("Нет подходящего подписанного пакета для этой модели и ОС.".into())
}
fn realtek_offer() -> Result<String, String> {
    let html = get("www.realtek.com", REALTEK_PAGE)?;
    for row in html
        .split("<tr")
        .skip(1)
        .filter_map(|r| r.split_once("</tr>").map(|v| v.0))
    {
        let cells: Vec<_> = row
            .split("<td")
            .skip(1)
            .filter_map(|c| {
                c.split_once('>')
                    .and_then(|v| v.1.split_once("</td>"))
                    .map(|v| v.0.trim())
            })
            .collect();
        if cells.len() >= 4
            && cells[1] == "Win10/Win11 Auto Installation Program (NDIS)"
            && numeric_version(cells[2]).is_some()
        {
            return Ok(cells[2].to_owned());
        }
    }
    Err("Не удалось определить версию пакета Realtek.".into())
}
fn numeric_version(s: &str) -> Option<Vec<u32>> {
    let parts: Option<Vec<_>> = s.split('.').map(|x| x.parse::<u32>().ok()).collect();
    parts.filter(|p| p.len() >= 2 && p.len() <= 5)
}
fn catalog_url(id: &str) -> String {
    let q: String = id
        .bytes()
        .map(|b| {
            if b.is_ascii_alphanumeric() || matches!(b, b'_' | b'-') {
                (b as char).to_string()
            } else {
                format!("%{b:02X}")
            }
        })
        .collect();
    format!("https://www.catalog.update.microsoft.com/Search.aspx?q={q}")
}
pub fn scan() -> Result<Scan, String> {
    let devices = inventory()?;
    let board = registry_string(r"HARDWARE\DESCRIPTION\System\BIOS", "BaseBoardProduct");
    let build = registry_string(
        r"SOFTWARE\Microsoft\Windows NT\CurrentVersion",
        "CurrentBuildNumber",
    )
    .parse::<u32>()
    .unwrap_or(0);
    let supported_os = build >= 10240 && cfg!(target_arch = "x86_64");
    let mut offers = Vec::new();
    let mut realtek = None;
    for d in devices {
        let mut offer = Offer {
            device: d.name.clone(),
            installed: d.version.clone(),
            source: "Каталог Microsoft".into(),
            status: "Поиск по аппаратному ID".into(),
            url: catalog_url(&d.hardware),
            package: None,
        };
        if d.hardware.starts_with("PCI\\VEN_10DE")
            && d.class.eq_ignore_ascii_case("Display")
            && d.name.contains("GeForce")
            && supported_os
        {
            offer.source = "NVIDIA".into();
            offer.url = "https://www.nvidia.com/en-us/drivers/".into();
            match nvidia_offer(&d, build) {
                Ok((status, url, package)) => {
                    offer.status = status;
                    offer.url = url;
                    offer.package = package;
                }
                Err(e) => offer.status = format!("Поиск не завершён · {e}"),
            }
        } else if d.hardware.starts_with("PCI\\VEN_10EC&DEV_8168") && supported_os {
            offer.source = "Realtek".into();
            offer.url = "https://www.realtek.com/Download/List?cate_id=584".into();
            let found = realtek.get_or_insert_with(realtek_offer);
            offer.status = match found {
                Ok(v) => format!("Пакет семейства PCIe {v} · сравните версию в установщике"),
                Err(e) => format!("Поиск не завершён · {e}"),
            };
        } else if board.contains("MPG X570 GAMING PLUS")
            && d.hardware
                .split("SUBSYS_")
                .nth(1)
                .and_then(|s| s.get(..8))
                .is_some_and(|s| {
                    if d.hardware.starts_with("HDAUDIO\\") {
                        s.starts_with("1462")
                    } else {
                        s.ends_with("1462")
                    }
                })
        {
            offer.source = "MSI".into();
            offer.status = "Страница драйверов платы · выберите ОС".into();
            offer.url = MSI_BOARD.into();
        } else if d.hardware.starts_with("PCI\\VEN_1022") {
            offer.source = "AMD".into();
            offer.status = "Подбор на сайте AMD · чипсет и устройства".into();
            offer.url = AMD_SUPPORT.into();
        }
        offers.push(offer);
    }
    offers.sort_by_key(|o| {
        if o.source == "NVIDIA" || o.source == "Realtek" {
            0
        } else if o.source == "Каталог Microsoft" {
            2
        } else {
            1
        }
    });
    Ok(Scan { board, offers })
}
pub fn open_page(url: &str) -> Result<(), String> {
    let allowed = url == MSI_BOARD
        || url == AMD_SUPPORT
        || url == "https://www.nvidia.com/en-us/drivers/"
        || url == "https://www.realtek.com/Download/List?cate_id=584"
        || url
            .strip_prefix("https://www.nvidia.com/en-us/drivers/details/")
            .and_then(|s| s.strip_suffix('/'))
            .is_some_and(|s| !s.is_empty() && s.chars().all(|c| c.is_ascii_digit()))
        || url
            .strip_prefix("https://www.catalog.update.microsoft.com/Search.aspx?q=")
            .is_some_and(|s| {
                !s.is_empty()
                    && s.bytes()
                        .all(|b| b.is_ascii_alphanumeric() || b"_%.-".contains(&b))
            });
    if !allowed {
        return Err("Адрес источника не разрешён.".into());
    }
    let result = unsafe {
        ShellExecuteW(
            ptr::null_mut(),
            disks::wide("open").as_ptr(),
            disks::wide(url).as_ptr(),
            ptr::null(),
            ptr::null(),
            SW_SHOWNORMAL,
        )
    };
    if result as isize <= 32 {
        Err("Не удалось открыть страницу в браузере.".into())
    } else {
        Ok(())
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn version_and_url_filters() {
        assert_eq!(nvidia_version("32.0.16.2147"), Some((621, 47)));
        assert_eq!(numeric_version("10.80.50"), Some(vec![10, 80, 50]));
        assert!(!catalog_url(r"PCI\VEN_10DE&DEV_2488").contains('&'));
        assert!(open_page("https://example.com/").is_err());
    }
    #[test]
    fn matches_exact_nvidia_model() {
        let page = r#"var nvProducts = ["GeForce | Series | GeForce RTX 3070", "GeForce | Series | GeForce RTX 3070 Ti"]; var nvProductsJson = ['{"pst":"120","d2":"933"}','{"pst":"120","d2":"924"}'];"#;
        assert_eq!(
            nvidia_product(page, "NVIDIA GeForce RTX 3070"),
            Some((120, 933))
        );
        assert_eq!(
            nvidia_product(page, "NVIDIA GeForce RTX 3070 Ti"),
            Some((120, 924))
        );
        assert_eq!(nvidia_product(page, "NVIDIA GeForce RTX 3080"), None);
    }
    #[test]
    fn inventory_has_current_devices() {
        assert!(!inventory().unwrap().is_empty());
    }
    #[test]
    #[ignore = "Requires internet access to vendor sites"]
    fn online_vendor_search() {
        let result = scan().unwrap();
        println!("Board: {}", result.board);
        for item in result
            .offers
            .iter()
            .filter(|o| o.source == "NVIDIA" || o.source == "Realtek")
        {
            println!(
                "{} | {} | {} | {} | package: {}",
                item.device,
                item.installed,
                item.source,
                item.status,
                item.package.is_some()
            );
            assert!(!item.status.contains("не завершён"));
        }
    }
}
