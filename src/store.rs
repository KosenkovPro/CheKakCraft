use super::*;
use serde_json::{json, Value};
use std::fs;
type R<T> = Result<T, String>;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn path() -> R<PathBuf> {
    Ok(library::root()?.with_file_name("catalog.signed"))
}
fn verified(data: &[u8]) -> R<Value> {
    use ed25519_dalek::{Signature, VerifyingKey};
    if data.len() < 64 {
        return Err("Нет подписи".into());
    }
    let (sig, body) = data.split_at(64);
    VerifyingKey::from_bytes(include_bytes!("catalog.pub"))
        .map_err(err)?
        .verify_strict(body, &Signature::from_slice(sig).map_err(err)?)
        .map_err(err)?;
    let v: Value = serde_json::from_slice(body).map_err(err)?;
    let _: Catalog = serde_json::from_slice(body).map_err(err)?;
    if v["schema"] != 1 {
        return Err("Схема каталога не поддерживается".into());
    }
    Ok(v)
}
fn local() -> Value {
    let builtin: Value = serde_json::from_str(include_str!("../ui/catalog.json")).unwrap();
    #[cfg(not(test))]
    if let Ok(v) = path()
        .and_then(|p| fs::read(p).map_err(err))
        .and_then(|data| verified(&data))
    {
        if v["revision"].as_u64() > builtin["revision"].as_u64() {
            return v;
        }
    }
    builtin
}
pub fn native(mut data: Value) -> Value {
    let key = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", "x86_64") => "windows_x64",
        ("linux", "x86_64") => "linux_x64",
        ("macos", "aarch64") => "macos_arm64",
        ("macos", "x86_64") => "macos_x64",
        _ => "unsupported",
    };
    data["target"] = json!(key);
    if key == "windows_x64" {
        for a in data["apps"].as_array_mut().unwrap() {
            if a["windows_v11"].is_object() {
                let pkg = a["windows_v11"].clone();
                a["windows_x64"] = pkg.clone();
                a["sourceOnly"] = json!(false);
                if a["windowsNote"].is_string() {
                    a["note"] = a["windowsNote"].clone()
                }
                if pkg["kind"] == "wsl" {
                    a["installers"] = json!([]);
                    continue;
                }
                if let Some(entry) = pkg["entrypoint"].as_str() {
                    a["exe"] = json!(entry.rsplit('/').next().unwrap());
                } else {
                    a["exe"] = pkg["localExe"].clone();
                    a["installers"] = json!([pkg])
                }
            }
        }
    }
    if key != "windows_x64" {
        for a in data["apps"].as_array_mut().unwrap() {
            a["exe"] = a[key]["exe"].clone();
            a["windows_x64"] = a[key].clone();
            a["installers"] = if a[key]["file"].as_str().is_some_and(|n| n.ends_with(".dmg")) {
                json!([a[key]])
            } else {
                json!([])
            };
            if !a["official"].is_string() {
                a["official"] = json!(format!(
                    "https://github.com/{}/releases",
                    a["github"].as_str().unwrap()
                ))
            }
        }
    }
    data
}
#[tauri::command]
pub fn snapshot() -> Value {
    native(local())
}
async fn read(url: &str) -> R<Vec<u8>> {
    let mut r = reqwest::Client::builder()
        .user_agent("CheKakCraft")
        .https_only(true)
        .timeout(std::time::Duration::from_secs(30))
        .build()
        .map_err(err)?
        .get(url)
        .send()
        .await
        .map_err(err)?
        .error_for_status()
        .map_err(err)?;
    let mut out = vec![];
    while let Some(c) = r.chunk().await.map_err(err)? {
        if out.len() + c.len() > 4_000_000 {
            return Err("Превышен размер".into());
        }
        out.extend_from_slice(&c)
    }
    Ok(out)
}
#[tauri::command]
pub async fn sync_catalog() -> R<Value> {
    let url = "https://raw.githubusercontent.com/KosenkovPro/CheKakCraftCatalog/main";
    let mut data = read(&format!("{url}/catalog.sig")).await?;
    data.extend(read(&format!("{url}/catalog.json")).await?);
    let next = verified(&data)?;
    if next["revision"].as_u64() > local()["revision"].as_u64() {
        let dest = path()?;
        let dir = dest.parent().unwrap();
        fs::create_dir_all(dir).map_err(err)?;
        let mut tmp = tempfile::NamedTempFile::new_in(dir).map_err(err)?;
        tmp.write_all(&data).map_err(err)?;
        tmp.persist(dest).map_err(err)?;
    }
    Ok(snapshot())
}
#[tauri::command]
pub async fn installer(id: String, index: usize) -> R<()> {
    if !cfg!(any(windows, target_os = "macos")) {
        return Err("Только Windows".into());
    }
    let a = lookup(&id)?;
    let p = a.installers.get(index).ok_or("Нет пакета")?;
    if !(cfg!(windows)
        && (p.file.ends_with(".exe")
            || p.file.ends_with(".msi")
            || p.file.ends_with(".msixbundle"))
        || cfg!(target_os = "macos") && p.file.ends_with(".dmg"))
    {
        return Err("Неверный тип".into());
    }
    let _guard = installer_lock()?;
    verify_and_open(&a, p).await
}
fn installer_lock() -> R<fs::File> {
    let dir = library::root()?;
    fs::create_dir_all(&dir).map_err(err)?;
    let f = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .write(true)
        .open(dir.join("installer.lock"))
        .map_err(err)?;
    f.try_lock().map_err(|_| "Уже запускается установщик")?;
    Ok(f)
}
async fn verify_and_open(a: &App, p: &Package) -> R<()> {
    let mut dir = library::downloads()?;
    if p.direct.is_some() {
        dir = dir.join(&a.id)
    } else if !p.file.ends_with(".dmg") {
        dir = dir.join(&a.id).join(&p.tag)
    }
    let path = fetch(a, p, dir, |_| {}).await?;
    let _file = check_file(std::path::Path::new(&path), p)?;
    open::that(path).map_err(err)
}
#[tauri::command]
pub async fn launcher_update(app: tauri::AppHandle, install: bool) -> R<Option<String>> {
    let repo = "KosenkovPro/CheKakCraft";
    let data: Value = serde_json::from_slice(
        &read(&format!(
            "https://api.github.com/repos/{repo}/releases/latest"
        ))
        .await?,
    )
    .map_err(err)?;
    let tag = data["tag_name"].as_str().ok_or("Нет тега")?;
    if data["prerelease"] != false
        || data["draft"] != false
        || library::number(tag)? <= library::number(env!("CARGO_PKG_VERSION"))?
    {
        return Ok(None);
    }
    let ext = match (std::env::consts::OS, std::env::consts::ARCH) {
        ("windows", _) => "x64-setup.exe",
        ("macos", "aarch64") => "aarch64.dmg",
        ("macos", _) => "x64.dmg",
        _ => {
            if std::path::Path::new("/etc/arch-release").exists() {
                ".pkg.tar.zst"
            } else if std::env::var_os("APPIMAGE").is_some() {
                ".AppImage"
            } else {
                ".deb"
            }
        }
    };
    let file = data["assets"]
        .as_array()
        .ok_or("Нет сборок")?
        .iter()
        .find(|f| f["name"].as_str().is_some_and(|s| s.ends_with(ext)))
        .ok_or("Нет сборки для ОС")?;
    let p = Package {
        direct: None,
        kind: None,
        entrypoint: None,
        file: file["name"].as_str().unwrap().into(),
        tag: tag.into(),
        bytes: file["size"].as_u64().ok_or("Нет размера")?,
        sha256: file["digest"]
            .as_str()
            .and_then(|s| s.strip_prefix("sha256:"))
            .filter(|x| x.len() == 64 && x.bytes().all(|c| c.is_ascii_hexdigit()))
            .ok_or("Нет SHA-256")?
            .into(),
    };
    if file["browser_download_url"] != url(repo, &p)? {
        return Err("Неожиданный источник".into());
    }
    if install {
        let a = App {
            id: "chekakcraft".into(),
            name: "CheKakCraft".into(),
            github: repo.into(),
            exe: None,
            source: None,
            official: None,
            license_url: String::new(),
            license_sha: None,
            windows_x64: None,
            installers: vec![],
        };
        if cfg!(target_os = "linux") {
            let dir = library::downloads()?;
            fetch(&a, &p, dir.clone(), |_| {}).await?;
            open::that(dir).map_err(err)?
        } else {
            verify_and_open(&a, &p).await?;
            if cfg!(windows) {
                app.exit(0)
            }
        }
    }
    Ok(Some(tag.into()))
}
pub fn tray(app: &mut tauri::App) -> tauri::Result<()> {
    use tauri::menu::MenuBuilder;
    let menu = MenuBuilder::new(app)
        .text("open", crate::languages::label("open_chekakcraft"))
        .text("quit", crate::languages::label("quit"))
        .build()?;
    tauri::tray::TrayIconBuilder::with_id("main-tray")
        .icon(app.default_window_icon().unwrap().clone())
        .tooltip("CheKakCraft")
        .menu(&menu)
        .on_menu_event(|app, event| match event.id().as_ref() {
            "open" => {
                if let Some(w) = app.get_webview_window("main") {
                    let _ = w.show();
                    let _ = w.unminimize();
                    let _ = w.set_focus();
                }
            }
            "quit" => app.exit(0),
            _ => {}
        })
        .build(app)?;
    Ok(())
}
#[tauri::command]
pub fn hide_to_tray(window: tauri::WebviewWindow) -> R<()> {
    if window.app_handle().tray_by_id("main-tray").is_none() {
        return window.minimize().map_err(err);
    }
    window.hide().map_err(err)
}
#[cfg(test)]
#[test]
fn rejects_fake_catalog() {
    assert!(verified(&[0; 80]).is_err())
}
#[test]
#[ignore]
fn live_catalog() {
    let v = tauri::async_runtime::block_on(sync_catalog()).unwrap();
    assert!(v["revision"].as_u64().unwrap() >= 4)
}
#[test]
#[ignore]
#[cfg(windows)]
fn live_installers() {
    let a = lookup("notepad-plus-plus").unwrap();
    for p in &a.installers {
        let path =
            tauri::async_runtime::block_on(fetch(&a, p, PathBuf::from("target/live"), |_| {}))
                .unwrap();
        check_file(PathBuf::from(path).as_path(), p).unwrap();
        println!("{} {}", p.file, p.bytes)
    }
}
