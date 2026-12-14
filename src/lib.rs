use serde::Deserialize;
use sha2::{Digest, Sha256};
use std::{io::Write, path::PathBuf, time::Instant};
use tauri::{Emitter, Manager};

#[derive(Deserialize)]
struct Catalog {
    apps: Vec<App>,
}
#[derive(Deserialize)]
struct App {
    name: String,
    exe: Option<String>,
    id: String,
    github: String,
    #[serde(rename = "licenseUrl")]
    license_url: String,
    #[serde(rename = "licenseSha256")]
    license_sha: Option<String>,
    source: Option<String>,
    official: Option<String>,
    #[serde(default)]
    installers: Vec<Package>,
    windows_x64: Option<Package>,
}
#[derive(Clone, serde::Serialize, Deserialize)]
struct Package {
    #[serde(default, rename = "url", skip_serializing_if = "Option::is_none")]
    direct: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    kind: Option<String>,
    #[serde(default, skip_serializing_if = "Option::is_none")]
    entrypoint: Option<String>,
    tag: String,
    file: String,
    bytes: u64,
    sha256: String,
}
fn catalog() -> Catalog {
    serde_json::from_value(store::snapshot()).expect("catalog")
}
fn lookup(id: &str) -> Result<App, String> {
    catalog()
        .apps
        .into_iter()
        .find(|a| a.id == id)
        .ok_or("Программа не найдена".into())
}
fn directory(_: &tauri::AppHandle) -> Result<PathBuf, String> {
    library::downloads()
}
#[tauri::command]
fn visit(app: tauri::AppHandle, id: String, kind: String) -> Result<(), String> {
    let target = match kind.as_str() {
        "folder" | "models" => {
            let mut path = directory(&app)?;
            if kind == "models" {
                path.push("Models");
            }
            std::fs::create_dir_all(&path).map_err(|e| e.to_string())?;
            return open::that(path).map_err(|e| e.to_string());
        }
        "store" => "https://chekak.store/".into(),
        "github" => format!("https://github.com/{}", lookup(&id)?.github),
        "secondLicense" => store::snapshot()["apps"]
            .as_array()
            .unwrap()
            .iter()
            .find(|a| a["id"] == id)
            .and_then(|a| a["secondLicense"].as_str())
            .ok_or("Нет ссылки")?
            .into(),
        "license" => lookup(&id)?.license_url,
        "source" => lookup(&id)?.source.ok_or("Нет ссылки")?,
        "official" => lookup(&id)?.official.ok_or("Нет ссылки")?,
        _ => return Err("Нет ссылки".into()),
    };
    if !target.starts_with("https://") {
        return Err("Недопустимый адрес".into());
    }
    open::that(target).map_err(|e| e.to_string())
}
fn url(repo: &str, p: &Package) -> Result<String, String> {
    if let Some(raw) = &p.direct {
        let u = reqwest::Url::parse(raw).map_err(|e| e.to_string())?;
        if u.scheme() != "https"
            || !u.username().is_empty()
            || u.password().is_some()
            || u.port().is_some()
            || !matches!(
                u.host_str(),
                Some(
                    "github.com"
                        | "raw.githubusercontent.com"
                        | "sourceforge.net"
                        | "download.blender.org"
                        | "td.telegram.org"
                        | "www.betterbird.eu"
                        | "download.calibre-ebook.com"
                        | "storage.googleapis.com"
                        | "download.todesktop.com"
                        | "download.documentfoundation.org"
                        | "www.farmanager.com"
                        | "cdn.files.community"
                        | "download-installer.cdn.mozilla.net"
                        | "download.gimp.org"
                        | "gnupg.org"
                        | "media.inkscape.org"
                        | "download.kde.org"
                        | "files.gpg4win.org"
                        | "dl.librewolf.net"
                        | "downloads.mixxx.org"
                        | "cdn.kde.org"
                        | "files.openscad.org"
                        | "qemu.weilnetz.de"
                        | "www.shutterencoder.com"
                        | "www.sumatrapdfreader.org"
                        | "archive.torproject.org"
                        | "download.virtualbox.org"
                        | "download.videolan.org"
                        | "ci.freerdp.com"
                        | "cdimage.ubuntu.com"
                        | "download-origin.cdn.mozilla.net"
                )
            )
            || p.bytes == 0
            || p.sha256.len() != 64
            || !p.sha256.bytes().all(|c| c.is_ascii_hexdigit())
            || p.file.is_empty()
            || p.file.contains("..")
            || !p
                .file
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-+ ()".contains(&b))
            || p.tag.is_empty()
            || p.tag.contains("..")
            || !p
                .tag
                .bytes()
                .all(|b| b.is_ascii_alphanumeric() || b"._-+".contains(&b))
        {
            return Err("Пакет вне списка доверенных источников".into());
        }
        return Ok(raw.clone());
    }
    if repo.split('/').count() != 2
        || [repo, &p.file, &p.tag].iter().any(|s| {
            s.contains("..")
                || !s
                    .bytes()
                    .all(|c| c.is_ascii_alphanumeric() || b"-_.+/".contains(&c))
        })
        || p.file.contains('/')
        || p.tag.contains('/')
        || !(p.file.ends_with(".zip")
            || [
                ".7z",
                ".tar.gz",
                ".exe",
                ".msi",
                ".dmg",
                ".deb",
                ".AppImage",
                ".zst",
            ]
            .iter()
            .any(|e| p.file.ends_with(e)))
    {
        return Err("Недопустимый пакет".into());
    }
    Ok(format!(
        "https://github.com/{repo}/releases/download/{}/{}",
        p.tag, p.file
    ))
}
fn verify(p: &Package, total: u64, h: Sha256) -> Result<(), String> {
    if total != p.bytes || format!("{:x}", h.finalize()) != p.sha256 {
        return Err("Размер или SHA-256 не совпадает".into());
    }
    Ok(())
}
#[tauri::command]
async fn download(app: tauri::AppHandle, id: String) -> Result<String, String> {
    transfer(&id, directory(&app)?, |total| {
        let _ = app.emit("progress", (&id, total));
    })
    .await
}
async fn transfer(id: &str, dir: PathBuf, progress: impl Fn(u64)) -> Result<String, String> {
    let entry = lookup(id)?;
    let p = entry.windows_x64.as_ref().ok_or("Нет пакета")?;
    let dir = if library::destination()?.is_some() {
        dir.join(id)
    } else {
        dir
    };
    fetch(&entry, p, dir, progress).await
}
mod downloads;
mod languages;
mod queue;
mod store;
use queue::fetch;
#[tauri::command]
async fn jobs() -> Result<Vec<serde_json::Value>, String> {
    tauri::async_runtime::spawn_blocking(queue::jobs)
        .await
        .map_err(|e| e.to_string())?
}
#[tauri::command]
fn control_job(id: String, action: String) -> Result<(), String> {
    queue::control(&id, &action)
}
fn check_file(path: &std::path::Path, p: &Package) -> Result<std::fs::File, String> {
    use std::io::{Read, Seek};
    let mut options = std::fs::OpenOptions::new();
    #[cfg(windows)]
    {
        use std::os::windows::fs::OpenOptionsExt;
        options.share_mode(1);
    }
    let mut file = options.read(true).open(path).map_err(|e| e.to_string())?;
    let mut hash = Sha256::new();
    let count = std::io::copy(&mut Read::by_ref(&mut file).take(p.bytes + 1), &mut hash)
        .map_err(|e| e.to_string())?;
    verify(p, count, hash)?;
    file.rewind().map_err(|e| e.to_string())?;
    Ok(file)
}
#[derive(serde::Serialize, Deserialize)]
struct Model {
    name: String,
    size: u64,
}
#[derive(Deserialize)]
struct OllamaList {
    models: Vec<Model>,
}

fn gguf(dir: &std::path::Path) -> Result<Vec<Model>, std::io::Error> {
    let mut models = Vec::new();
    if !dir.try_exists()? {
        return Ok(models);
    }
    for entry in std::fs::read_dir(dir)? {
        let entry = entry?;
        let name = entry.file_name().to_string_lossy().into_owned();
        if entry.file_type()?.is_file() && name.to_ascii_lowercase().ends_with(".gguf") {
            models.push(Model {
                name,
                size: entry.metadata()?.len(),
            });
        }
    }
    models.sort_by(|a, b| a.name.cmp(&b.name));
    Ok(models)
}

#[tauri::command]
fn local_models(app: tauri::AppHandle) -> Result<Vec<Model>, String> {
    gguf(&directory(&app)?.join("Models")).map_err(|e| e.to_string())
}

#[tauri::command]
async fn ollama_models() -> Result<Vec<Model>, String> {
    let client = reqwest::Client::builder()
        .no_proxy()
        .redirect(reqwest::redirect::Policy::none())
        .timeout(std::time::Duration::from_secs(4))
        .build()
        .map_err(|e| e.to_string())?;
    let response = client
        .get("http://127.0.0.1:11434/api/tags")
        .send()
        .await
        .and_then(|r| r.error_for_status())
        .map_err(|_| "Локальный сервер Ollama недоступен")?;
    response
        .json::<OllamaList>()
        .await
        .map(|r| r.models)
        .map_err(|_| "Не удалось прочитать список Ollama".into())
}
mod library;
#[cfg(windows)]
mod subsystem;
#[cfg(windows)]
mod windows_packages;
fn subsystem_inventory() -> serde_json::Value {
    #[cfg(windows)]
    {
        subsystem::receipts()
    }
    #[cfg(not(windows))]
    {
        serde_json::json!({})
    }
}
#[tauri::command]
async fn inventory() -> Result<serde_json::Value, String> {
    Ok(
        serde_json::json!({"subsystem":subsystem_inventory(),"local":library::states()?,"external":library::external(),"root":library::default_apps()?,"cache":library::downloads()?,"preferences":downloads::settings()?}),
    )
}
#[tauri::command]
async fn manage(id: String, action: String, enabled: bool) -> Result<String, String> {
    #[cfg(windows)]
    if matches!(id.as_str(), "ardour" | "remmina") {
        return subsystem::manage(&id, &action).await;
    }
    library::operate(&id, &action, enabled).await
}
pub fn run() {
    tauri::Builder::default()
        .setup(|app| {
            if let Err(e) = store::tray(app) {
                eprintln!("{e}")
            }
            Ok(())
        })
        .invoke_handler(tauri::generate_handler![
            store::snapshot,
            store::sync_catalog,
            store::installer,
            store::launcher_update,
            store::hide_to_tray,
            jobs,
            queue::parallelism,
            control_job,
            inventory,
            library::choose_library,
            languages::set_language,
            downloads::set_downloads,
            downloads::get_source,
            downloads::cached_packages,
            manage,
            visit,
            download,
            local_models,
            ollama_models
        ])
        .run(tauri::generate_context!())
        .expect("CheKakCraft");
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    #[ignore = "Downloads a release from GitHub"]
    fn live_download() {
        for id in ["soundcraft", "librehardwaremonitor"] {
            let dir = PathBuf::from("target").join(format!("test-download-{}", std::process::id()));
            let path = tauri::async_runtime::block_on(transfer(id, dir, |_| {})).unwrap();
            assert_eq!(
                std::fs::metadata(path).unwrap().len(),
                lookup(id).unwrap().windows_x64.unwrap().bytes
            );
        }
    }
    #[test]
    fn gguf_only() {
        let path = PathBuf::from("target").join(format!("test-models-{}", std::process::id()));
        std::fs::create_dir_all(&path).unwrap();
        std::fs::write(path.join("one.GGUF"), b"test").unwrap();
        std::fs::write(path.join("two.gguf.part"), b"test").unwrap();
        let models = gguf(&path).unwrap();
        assert_eq!(models.len(), 1);
        assert_eq!(models[0].size, 4);
    }
    #[test]
    fn packages() {
        let items = catalog().apps;
        assert!(items.len() >= 70);
        let mut ids = std::collections::HashSet::new();
        for a in items {
            assert!(ids.insert(a.id.clone()));
            assert!(a.license_url.starts_with("https://"));
            if let Some(p) = a.windows_x64 {
                assert!(url(&a.github, &p).is_ok());
                assert_eq!(p.sha256.len(), 64);
                assert!(p.bytes > 0);
                assert!(
                    !cfg!(windows) || !p.file.contains("arm64") || p.file.contains("x64_arm64")
                );
            } else {
                assert!(a.official.unwrap().starts_with("https://"));
            }
        }
    }
    #[test]
    fn rejects_bad_hash_and_size() {
        let mut p = lookup("pandoc").unwrap().windows_x64.unwrap();
        p.bytes = 0;
        assert!(verify(&p, 0, Sha256::new()).is_err());
        p.sha256 = format!("{:x}", Sha256::digest([]));
        assert!(verify(&p, 1, Sha256::new()).is_err());
        assert!(verify(&p, 0, Sha256::new()).is_ok());
        p.file = "../test.zip".into();
        assert!(url("test/app", &p).is_err());
    }
}
pub mod mcp;
