use super::*;
use serde::Serialize;
use std::{fs, path::Path, time::Duration};
type R<T> = Result<T, String>;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

#[derive(Default, Serialize, Deserialize)]
#[serde(default)]
pub struct Settings {
    pub folder: Option<PathBuf>,
    pub sources: bool,
}
fn config() -> R<PathBuf> {
    Ok(library::root()?.with_file_name("downloads.json"))
}
fn read(path: &Path) -> R<Settings> {
    if !path.try_exists().map_err(err)? {
        return Ok(Settings::default());
    }
    let pref: Settings = serde_json::from_slice(&fs::read(path).map_err(err)?).map_err(err)?;
    if pref.folder.as_ref().is_some_and(|p| !p.is_absolute()) {
        return Err("Папка загрузок должна иметь полный путь".into());
    }
    Ok(pref)
}
pub fn settings() -> R<Settings> {
    read(&config()?)
}
fn persist(file: &Path, pref: &Settings) -> R<()> {
    let parent = file.parent().ok_or("Недоступен профиль")?;
    fs::create_dir_all(parent).map_err(err)?;
    let mut tmp = tempfile::NamedTempFile::new_in(parent).map_err(err)?;
    serde_json::to_writer(&mut tmp, pref).map_err(err)?;
    tmp.as_file().sync_all().map_err(err)?;
    tmp.persist(file).map_err(err)?;
    Ok(())
}
#[tauri::command]
pub fn set_downloads(action: String, enabled: bool) -> R<bool> {
    let new_folder = if action == "pick" {
        let Some(dir) = rfd::FileDialog::new()
            .set_title(languages::label("downloads_and_existing_packages"))
            .set_directory(library::downloads()?)
            .pick_folder()
        else {
            return Ok(false);
        };
        tempfile::NamedTempFile::new_in(&dir).map_err(err)?;
        Some(dir)
    } else {
        None
    };
    static WRITER: std::sync::Mutex<()> = std::sync::Mutex::new(());
    let _guard = WRITER.lock().map_err(err)?;
    let mut pref = settings()?;
    match action.as_str() {
        "pick" | "default" => {
            if queue::jobs()?
                .iter()
                .any(|j| j["active"] == true || j["state"] == "paused")
            {
                return Err("Сначала завершите или отмените загрузки".into());
            }
            pref.folder = new_folder
        }
        "sources" => pref.sources = enabled,
        _ => return Err("Неизвестная настройка".into()),
    }
    persist(&config()?, &pref)?;
    Ok(true)
}

// Files are only candidates until fetch() verifies the complete SHA-256.
fn candidate(base: &Path, id: &str, p: &Package) -> Option<PathBuf> {
    [
        base.join(id).join(&p.file),
        base.join(&p.file),
        base.join(id).join(&p.tag).join(&p.file),
    ]
    .into_iter()
    .find(|f| {
        f.symlink_metadata()
            .is_ok_and(|m| m.is_file() && m.len() == p.bytes)
    })
}
#[cfg(not(test))]
pub fn existing(app: &App, p: &Package) -> Option<PathBuf> {
    let base = library::downloads().ok()?;
    candidate(&base, &app.id, p)
}
#[tauri::command]
pub async fn cached_packages() -> R<Vec<String>> {
    tauri::async_runtime::spawn_blocking(|| {
        let base = library::downloads()?;
        Ok(catalog()
            .apps
            .into_iter()
            .filter_map(|a| {
                let p = a.windows_x64.as_ref()?;
                url(&a.github, p).ok()?;
                candidate(&base, &a.id, p).map(|_| a.id)
            })
            .collect())
    })
    .await
    .map_err(err)?
}
fn safe(s: &str) -> bool {
    !s.is_empty()
        && s.len() <= 120
        && s != "."
        && s != ".."
        && s.bytes()
            .all(|c| c.is_ascii_alphanumeric() || b"._-+".contains(&c))
}
fn archive_url(a: &App, tag: &str) -> R<String> {
    if !safe(tag) || !safe(&a.id) {
        return Err("Неподдерживаемый тег исходников".into());
    }
    if let Some(repo) = &a.source {
        match repo.as_str() {
            "https://gitlab.com/inkscape/inkscape"
            | "https://gitlab.torproject.org/tpo/applications/tor-browser" => {
                let name = repo.rsplit('/').next().unwrap();
                return Ok(format!("{repo}/-/archive/{tag}/{name}-{tag}.zip"));
            }
            _ => return Err("Архив исходников недоступен. Используйте ссылку «Код»".into()),
        }
    }
    let (owner, repo) = a.github.split_once('/').ok_or("Нет репозитория")?;
    if !safe(owner) || !safe(repo) {
        return Err("Некорректное имя проекта".into());
    }
    Ok(format!(
        "https://codeload.github.com/{owner}/{repo}/zip/refs/tags/{tag}"
    ))
}
async fn archive(a: &App, tag: &str, base: &Path) -> R<String> {
    let mut refs = vec![tag.to_owned()];
    if tag.starts_with(|c: char| c.is_ascii_digit()) {
        refs.push(format!("v{tag}"))
    } else if let Some(v) = tag.strip_prefix('v') {
        refs.push(v.to_string())
    }
    let client = reqwest::Client::builder()
        .user_agent("CheKakCraft")
        .https_only(true)
        .timeout(Duration::from_secs(600))
        .build()
        .map_err(err)?;
    for reference in refs {
        let url = archive_url(a, &reference)?;
        let dir = base.join("Sources").join(&a.id);
        fs::create_dir_all(&dir).map_err(err)?;
        let dest = dir.join(format!("{}-{reference}.zip", a.id));
        if dest.exists() {
            zip::ZipArchive::new(fs::File::open(&dest).map_err(err)?).map_err(err)?;
            return Ok(dest.display().to_string());
        }
        let mut response = client.get(url).send().await.map_err(err)?;
        if response.status() == reqwest::StatusCode::NOT_FOUND {
            continue;
        }
        response.error_for_status_ref().map_err(err)?;
        let mut tmp = tempfile::NamedTempFile::new_in(&dir).map_err(err)?;
        let mut size = 0u64;
        while let Some(chunk) = response.chunk().await.map_err(err)? {
            size += chunk.len() as u64;
            if size > 1024 * 1024 * 1024 {
                return Err("Архив исходников больше 1 ГБ".into());
            }
            tmp.write_all(&chunk).map_err(err)?;
        }
        tmp.as_file().sync_all().map_err(err)?;
        if zip::ZipArchive::new(tmp.as_file_mut())
            .map_err(err)?
            .is_empty()
        {
            return Err("Пустой архив исходников".into());
        }
        tmp.persist_noclobber(&dest).map_err(err)?;
        return Ok(dest.display().to_string());
    }
    Err(format!("В репозитории нет архива тега {tag}"))
}
pub async fn source(a: &App, tag: &str) -> R<String> {
    archive(a, tag, &library::downloads()?).await
}
#[tauri::command]
pub async fn get_source(id: String) -> R<String> {
    if !settings()?.sources {
        return Err("Включите загрузку исходников в разделе «Загрузки»".into());
    }
    let app = lookup(&id)?;
    let states = library::states()?;
    let tag = states
        .get(&id)
        .and_then(|s| s.current.as_ref())
        .map(|x| x.tag.as_str())
        .or_else(|| app.windows_x64.as_ref().map(|p| p.tag.as_str()))
        .ok_or("Нет версии")?;
    source(&app, tag).await
}
#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn existing_packages_still_require_hash() {
        let tmp = tempfile::tempdir().unwrap();
        let mut p = lookup("rclone").unwrap().windows_x64.unwrap();
        p.bytes = 3;
        let path = tmp.path().join(&p.file);
        fs::write(&path, b"bad").unwrap();
        assert_eq!(candidate(tmp.path(), "rclone", &p), Some(path.clone()));
        assert!(check_file(&path, &p).is_err());
        p.sha256 = format!("{:x}", Sha256::digest(b"abc"));
        let dir = tmp.path().join("rclone");
        fs::create_dir(&dir).unwrap();
        let nested = dir.join(&p.file);
        fs::write(&nested, b"abc").unwrap();
        assert_eq!(candidate(tmp.path(), "rclone", &p), Some(nested.clone()));
        check_file(&nested, &p).unwrap();
    }
    #[test]
    fn download_preferences() {
        let tmp = tempfile::tempdir().unwrap();
        let file = tmp.path().join("settings.json");
        assert!(!read(&file).unwrap().sources);
        persist(
            &file,
            &Settings {
                folder: Some(tmp.path().to_owned()),
                sources: true,
            },
        )
        .unwrap();
        let prefs = read(&file).unwrap();
        assert!(prefs.sources);
        assert_eq!(prefs.folder.as_deref(), Some(tmp.path()));
        let mut app = lookup("wordcraft").unwrap();
        assert!(archive_url(&app, "../../x").is_err());
        assert!(archive_url(&app, "v1.0").unwrap().ends_with("/tags/v1.0"));
        app.github = "other/repo/invalid".into();
        assert!(archive_url(&app, "v1").is_err());
    }
    #[test]
    #[ignore]
    fn live_source_archive() {
        let tmp = tempfile::tempdir().unwrap();
        let app = lookup("wordcraft").unwrap();
        let path = tauri::async_runtime::block_on(archive(&app, "v0.21.0", tmp.path())).unwrap();
        assert!(Path::new(&path).is_file());
        assert_eq!(
            tauri::async_runtime::block_on(archive(&app, "v0.21.0", tmp.path())).unwrap(),
            path
        );
        println!("{path}")
    }
}
