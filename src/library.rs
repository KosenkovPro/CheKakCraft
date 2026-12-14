use super::*;
use serde::Serialize;
use std::{collections::BTreeMap, fs, path::Path};
pub type ResultOf<T> = Result<T, String>;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}

#[derive(Default, Serialize, Deserialize, Clone)]
pub struct State {
    pub current: Option<Installed>,
    previous: Option<Installed>,
    #[serde(default)]
    archived: Option<Installed>,
    #[serde(default)]
    location: Option<PathBuf>,
    pub auto: bool,
    pub agent: bool,
    pub pinned: bool,
}
#[derive(Serialize, Deserialize, Clone)]
pub struct Installed {
    pub tag: String,
    folder: String,
    executable: PathBuf,
    hash: String,
}
// A portable install keeps one index for the desktop and its sibling MCP binary.
// Only an explicitly provisioned profile opts in, never an arbitrary Apps folder.
fn portable_profile(exe: &Path) -> ResultOf<Option<PathBuf>> {
    let launcher = exe.parent().ok_or("Недоступна папка лаунчера")?;
    let profile = launcher.join("portable");
    if !profile.try_exists().map_err(err)? {
        return Ok(None);
    }
    if !profile.join("Library").is_dir() {
        return Err(format!(
            "Не найден индекс библиотеки в {}",
            profile.display()
        ));
    }
    Ok(Some(profile))
}
pub fn root() -> ResultOf<PathBuf> {
    if let Some(profile) = portable_profile(&std::env::current_exe().map_err(err)?)? {
        return Ok(profile.join("Library"));
    }
    Ok(dirs::data_local_dir()
        .ok_or("Недоступен профиль пользователя")?
        .join("CheKakCraft")
        .join("Library"))
}
pub fn destination() -> ResultOf<Option<PathBuf>> {
    read_destination(&root()?)
}
fn read_destination(index: &Path) -> ResultOf<Option<PathBuf>> {
    let path = index.with_file_name("destination.json");
    if !path.try_exists().map_err(err)? {
        if let Some(profile) = index.parent().filter(|p| p.ends_with("portable")) {
            let base = profile
                .parent()
                .and_then(Path::parent)
                .ok_or("Нет папки библиотеки")?;
            if !base.join("Apps").is_dir() {
                return Err(format!("Не найдена папка Apps в {}", base.display()));
            }
            return Ok(Some(base.to_owned()));
        }
        // A 1.1.0 profile may still have the install records after losing its
        // destination setting. Only infer an unambiguous managed Apps layout.
        return infer_destination(index);
    }
    let v: PathBuf = serde_json::from_slice(&fs::read(path).map_err(err)?).map_err(err)?;
    if !v.is_absolute() {
        return Err("Папка библиотеки не задана".into());
    }
    Ok(Some(v))
}
fn infer_destination(index: &Path) -> ResultOf<Option<PathBuf>> {
    if !index.try_exists().map_err(err)? {
        return Ok(None);
    }
    let mut found = None;
    for entry in fs::read_dir(index).map_err(err)? {
        let entry = entry.map_err(err)?;
        if !entry.file_type().map_err(err)?.is_dir() {
            continue;
        }
        let Ok(s) = state(&entry.path()) else {
            continue;
        };
        let Some(location) = s.location else { continue };
        if s.current.is_none()
            || !location.is_absolute()
            || location.file_name() != Some(entry.file_name().as_os_str())
        {
            continue;
        }
        let Some(base) = location
            .parent()
            .filter(|p| p.ends_with("Apps"))
            .and_then(Path::parent)
        else {
            continue;
        };
        if found.as_deref().is_some_and(|p| p != base) {
            return Ok(None);
        }
        found = Some(base.to_owned());
    }
    Ok(found)
}
#[test]
fn recover_missing_destination() {
    let tmp = tempfile::tempdir().unwrap();
    let index = tmp.path().join("Library");
    let dir = index.join("sample");
    fs::create_dir_all(&dir).unwrap();
    assert!(read_destination(&index).unwrap().is_none());
    let data = State {
        location: Some(tmp.path().join("Apps/sample")),
        current: Some(Installed {
            tag: "1".into(),
            folder: "release".into(),
            executable: "sample.exe".into(),
            hash: "test".into(),
        }),
        ..Default::default()
    };
    save(&dir, &data).unwrap();
    assert_eq!(
        read_destination(&index).unwrap().as_deref(),
        Some(tmp.path())
    );
}
#[test]
fn portable_library_restart() {
    let tmp = tempfile::tempdir().unwrap();
    let home = tmp.path();
    let launcher = home.join("Launcher");
    let index = launcher.join("portable/Library");
    fs::create_dir_all(home.join("Apps")).unwrap();
    assert!(portable_profile(&launcher.join("chekakcraft.exe"))
        .unwrap()
        .is_none());
    fs::create_dir_all(&index).unwrap();
    for binary in ["chekakcraft.exe", "chekakcraft-mcp.exe"] {
        let profile = portable_profile(&launcher.join(binary)).unwrap().unwrap();
        assert_eq!(profile.join("Library"), index);
        assert_eq!(read_destination(&index).unwrap().as_deref(), Some(home));
    }
    let settings = index.with_file_name("destination.json");
    let other = home.join("other");
    fs::write(&settings, serde_json::to_vec(&other).unwrap()).unwrap();
    assert_eq!(read_destination(&index).unwrap(), Some(other));
    fs::write(&settings, b"broken").unwrap();
    assert!(read_destination(&index).is_err());
}
pub fn default_apps() -> ResultOf<PathBuf> {
    Ok(destination()?.map(|p| p.join("Apps")).unwrap_or(root()?))
}
#[tauri::command]
pub fn choose_library() -> ResultOf<bool> {
    let Some(dir) = rfd::FileDialog::new()
        .set_title(languages::label("chekakcraft_library_apps_and_cache"))
        .pick_folder()
    else {
        return Ok(false);
    };
    for name in ["Apps", "Cache"] {
        let path = dir.join(name);
        fs::create_dir_all(&path).map_err(err)?;
        tempfile::NamedTempFile::new_in(&path).map_err(err)?;
    }
    let dest = root()?.with_file_name("destination.json");
    let parent = dest.parent().unwrap();
    fs::create_dir_all(parent).map_err(err)?;
    let mut tmp = tempfile::NamedTempFile::new_in(parent).map_err(err)?;
    serde_json::to_writer(&mut tmp, &dir).map_err(err)?;
    tmp.persist(dest).map_err(err)?;
    Ok(true)
}
pub fn downloads() -> ResultOf<PathBuf> {
    if let Some(dir) = downloads::settings()?.folder {
        return Ok(dir);
    }
    if let Some(dir) = destination()? {
        return Ok(dir.join("Cache"));
    }

    Ok(dirs::download_dir()
        .or_else(|| dirs::home_dir().map(|p| p.join("Downloads")))
        .ok_or("Нет папки загрузок")?
        .join("CheKakCraft"))
}
fn lock(dir: &Path) -> ResultOf<fs::File> {
    fs::create_dir_all(dir).map_err(err)?;
    let f = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(dir.join(".lock"))
        .map_err(err)?;
    f.try_lock().map_err(|_| "Операция уже выполняется")?;
    Ok(f)
}
fn state(dir: &Path) -> ResultOf<State> {
    let file = dir.join("state.json");
    if !file.try_exists().map_err(err)? {
        return Ok(State::default());
    }
    serde_json::from_slice(&fs::read(file).map_err(err)?).map_err(err)
}
fn save(dir: &Path, data: &State) -> ResultOf<()> {
    let mut tmp = tempfile::NamedTempFile::new_in(dir).map_err(err)?;
    serde_json::to_writer_pretty(&mut tmp, data).map_err(err)?;
    tmp.as_file().sync_all().map_err(err)?;
    tmp.persist(dir.join("state.json")).map_err(err)?;
    Ok(())
}
fn storage(dir: &Path, s: &State) -> PathBuf {
    s.location.as_deref().unwrap_or(dir).to_path_buf()
}
fn executable(dir: &Path, info: &Installed, entry: &App) -> ResultOf<PathBuf> {
    let path = dir
        .join(&info.folder)
        .join(&info.executable)
        .canonicalize()
        .map_err(err)?;
    if !path.starts_with(dir.canonicalize().map_err(err)?)
        || !path
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .eq_ignore_ascii_case(
                &entry
                    .exe
                    .as_deref()
                    .ok_or("Нет EXE")?
                    .replace("{tag}", &info.tag),
            )
    {
        return Err("Неожиданный путь запуска".into());
    }
    Ok(path)
}
pub(super) fn hash(path: &Path) -> ResultOf<String> {
    let mut h = Sha256::new();
    std::io::copy(&mut fs::File::open(path).map_err(err)?, &mut h).map_err(err)?;
    Ok(format!("{:x}", h.finalize()))
}
fn extract(file: fs::File, folder: &Path, exe: &str, name: &str) -> ResultOf<PathBuf> {
    #[cfg(target_os = "linux")]
    if name.ends_with(".AppImage") {
        if exe.contains(['/', ':', '\\']) || !exe.ends_with(".AppImage") {
            return Err("Путь AppImage".into());
        }
        let mut dest = fs::File::create_new(folder.join(exe)).map_err(err)?;
        std::io::copy(&mut &file, &mut dest).map_err(err)?;
        dest.sync_all().map_err(err)?;
        return validate(folder, exe.into());
    }
    if name.ends_with(".zip") {
        return unpack(file, folder, exe);
    }
    let mut found = None;
    let mut left = 12u64 << 30;
    let mut count = 0;
    let mut save =
        |rel: &Path, is_dir: bool, size: u64, input: &mut dyn std::io::Read| -> ResultOf<()> {
            count += 1;
            if count > 100000
                || rel.to_string_lossy().contains(':')
                || rel.components().any(|c| {
                    !matches!(
                        c,
                        std::path::Component::Normal(_) | std::path::Component::CurDir
                    )
                })
            {
                return Err("Недопустимый путь".into());
            }
            let dest = folder.join(rel);
            if is_dir {
                return fs::create_dir_all(dest).map_err(err);
            }
            left = left.checked_sub(size).ok_or("Превышен размер")?;
            fs::create_dir_all(dest.parent().ok_or("Нет папки")?).map_err(err)?;
            let mut out = fs::File::create_new(dest).map_err(err)?;
            if std::io::copy(&mut std::io::Read::take(input, size + 1), &mut out).map_err(err)?
                != size
            {
                return Err("Ошибка размера".into());
            }
            if rel
                .file_name()
                .unwrap_or_default()
                .to_string_lossy()
                .eq_ignore_ascii_case(exe)
                && found.replace(rel.to_owned()).is_some()
            {
                return Err("Неоднозначный файл".into());
            }
            Ok(())
        };
    if name.ends_with(".7z") {
        let mut ar = sevenz_rust2::ArchiveReader::new_with_memory_limit(
            file,
            sevenz_rust2::Password::empty(),
            524288,
        )
        .map_err(err)?;
        ar.for_each_entries(|e, r| {
            save(Path::new(e.name()), e.is_directory(), e.size(), r)
                .map_err(|e| sevenz_rust2::Error::Other(e.into()))?;
            Ok(true)
        })
        .map_err(err)?;
    } else if name.ends_with(".tar.gz") {
        let mut ar = tar::Archive::new(flate2::read::GzDecoder::new(file));
        for e in ar.entries().map_err(err)? {
            let mut e = e.map_err(err)?;
            let kind = e.header().entry_type();
            if kind.is_symlink() || kind.is_hard_link() {
                continue;
            }
            if !kind.is_file() && !kind.is_dir() {
                return Err("Недопустимый тип файла".into());
            }
            save(
                &e.path().map_err(err)?.into_owned(),
                kind.is_dir(),
                e.size(),
                &mut e,
            )?;
        }
    } else {
        return Err("Формат не поддерживается".into());
    }
    validate(folder, found.ok_or("Нет исполняемого файла")?)
}
fn unpack(file: fs::File, folder: &Path, exe: &str) -> ResultOf<PathBuf> {
    use std::io::Read;
    let mut archive = zip::ZipArchive::new(file).map_err(err)?;
    if archive.len() > 100_000 {
        return Err("Слишком много файлов".into());
    }
    let mut remaining = 12_u64 * 1024 * 1024 * 1024;
    let mut found = None;
    for i in 0..archive.len() {
        let mut item = archive.by_index(i).map_err(err)?;
        let rel = item.enclosed_name().ok_or("Некорректный путь в архиве")?;
        if item.is_symlink()
            || item.name().contains(':')
            || rel.components().any(|c| {
                !matches!(
                    c,
                    std::path::Component::Normal(_) | std::path::Component::CurDir
                )
            })
        {
            return Err("Недопустимый элемент ZIP".into());
        }
        let dest = folder.join(&rel);
        if item.is_dir() {
            fs::create_dir_all(dest).map_err(err)?;
            continue;
        }
        let size = item.size();
        remaining = remaining
            .checked_sub(size)
            .ok_or("Превышен размер распаковки")?;
        fs::create_dir_all(dest.parent().ok_or("Нет папки")?).map_err(err)?;
        let mut out = fs::File::create_new(&dest).map_err(err)?;
        if std::io::copy(&mut item.by_ref().take(size + 1), &mut out).map_err(err)? != size {
            return Err("Неполный файл".into());
        }
        if rel
            .file_name()
            .unwrap_or_default()
            .to_string_lossy()
            .eq_ignore_ascii_case(exe)
        {
            if found.is_some() {
                return Err("Несколько совпадений EXE".into());
            }
            found = Some(rel.to_path_buf());
        }
    }
    let path = found.ok_or("В архиве отсутствует ожидаемый EXE")?;
    validate(folder, path)
}
pub(super) fn validate(folder: &Path, path: PathBuf) -> ResultOf<PathBuf> {
    use std::io::Read;
    let mut f = fs::File::open(folder.join(&path)).map_err(err)?;
    let mut header = [0; 64];
    f.read_exact(&mut header).map_err(err)?;
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        #[cfg(target_os = "linux")]
        if &header[..5] != b"\x7fELF\x02" || header[18] != 62 {
            return Err("Ожидался ELF x64".into());
        }
        #[cfg(target_os = "macos")]
        if !matches!(&header[..4], b"\xcf\xfa\xed\xfe" | b"\xca\xfe\xba\xbe") {
            return Err("Ожидался Mach-O".into());
        }
        f.set_permissions(fs::Permissions::from_mode(0o755))
            .map_err(err)?;
    }
    #[cfg(windows)]
    {
        use std::io::{Seek, SeekFrom};
        f.seek(SeekFrom::Start(
            u32::from_le_bytes(header[60..].try_into().unwrap()) as u64,
        ))
        .map_err(err)?;
        let mut pe = [0; 6];
        f.read_exact(&mut pe).map_err(err)?;
        if &header[..2] != b"MZ" || !matches!(&pe, b"PE\0\0\x64\x86" | b"PE\0\0\x4c\x01") {
            return Err("Нет совместимого EXE Windows x64/x86".into());
        }
    }
    Ok(path)
}
#[cfg(unix)]
fn running(name: &str) -> ResultOf<bool> {
    let ps = std::process::Command::new("ps")
        .args(["-A", "-o", "comm="])
        .output()
        .map_err(err)?;
    if !ps.status.success() {
        return Err("Не удалось проверить процессы".into());
    }
    Ok(String::from_utf8_lossy(&ps.stdout).lines().any(|line| {
        Path::new(line.trim())
            .file_name()
            .is_some_and(|n| n == name)
    }))
}
#[cfg(windows)]
fn running(name: &str) -> ResultOf<bool> {
    use windows_sys::Win32::{
        Foundation::{CloseHandle, INVALID_HANDLE_VALUE},
        System::Diagnostics::ToolHelp::*,
    };
    // Only the image name is needed. A matching process in another folder also postpones updates.
    unsafe {
        let snap = CreateToolhelp32Snapshot(TH32CS_SNAPPROCESS, 0);
        if snap == INVALID_HANDLE_VALUE {
            return Err("Не удалось проверить запущенные приложения".into());
        }
        let mut p: PROCESSENTRY32W = std::mem::zeroed();
        p.dwSize = std::mem::size_of_val(&p) as u32;
        let mut next = Process32FirstW(snap, &mut p);
        if next == 0 {
            CloseHandle(snap);
            return Err("Нет списка процессов".into());
        }
        while next != 0 {
            let end = p
                .szExeFile
                .iter()
                .position(|&x| x == 0)
                .unwrap_or(p.szExeFile.len());
            if String::from_utf16_lossy(&p.szExeFile[..end]).eq_ignore_ascii_case(name) {
                CloseHandle(snap);
                return Ok(true);
            }
            next = Process32NextW(snap, &mut p);
        }
        CloseHandle(snap);
    }
    Ok(false)
}
fn activate(dir: &Path, entry: &App, p: &Package, archive: &Path, mut s: State) -> ResultOf<State> {
    let exe = &entry
        .exe
        .as_deref()
        .ok_or("Не поддерживается")?
        .replace("{tag}", &p.tag);
    let data = storage(dir, &s);
    fs::create_dir_all(&data).map_err(err)?;
    let staging = tempfile::Builder::new()
        .prefix("release-")
        .tempdir_in(&data)
        .map_err(err)?;
    let verified = check_file(archive, p)?;
    #[cfg(windows)]
    let rel = if p.direct.is_some() {
        windows_packages::extract(p, archive, staging.path())?
    } else {
        extract(verified, staging.path(), exe, &p.file)?
    };
    #[cfg(not(windows))]
    let rel = extract(verified, staging.path(), exe, &p.file)?;
    if s.current.is_some()
        && running(
            &entry
                .exe
                .as_deref()
                .unwrap()
                .replace("{tag}", &s.current.as_ref().unwrap().tag),
        )?
    {
        return Err("waiting_for_exit".into());
    }
    let current = Installed {
        folder: staging.path().file_name().unwrap().to_string_lossy().into(),
        hash: hash(&staging.path().join(&rel))?,
        tag: p.tag.clone(),
        executable: rel,
    };
    s.previous = s.current.replace(current);
    save(dir, &s)?;
    let _ = staging.keep();
    Ok(s)
}
async fn verify_terms(a: &App, tag: &str) -> ResultOf<()> {
    let expected = a.license_sha.as_ref().ok_or("Не проверена лицензия")?;
    let filename = a
        .license_url
        .rsplit('/')
        .next()
        .ok_or("Нет файла лицензии")?;
    let uri = format!(
        "https://raw.githubusercontent.com/{}/{}/{}",
        a.github, tag, filename
    );
    let response = reqwest::Client::builder()
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(err)?
        .get(uri)
        .send()
        .await
        .map_err(err)?
        .error_for_status()
        .map_err(err)?;
    let bytes = response.bytes().await.map_err(err)?;
    if format!("{:x}", Sha256::digest(&bytes)) != *expected {
        return Err(
            "Файл лицензии изменился. Обновление отложено до повторной проверки каталога.".into(),
        );
    }
    Ok(())
}
fn version(tag: &str) -> Option<[u32; 4]> {
    let n = tag.strip_prefix('v').unwrap_or(tag);
    let n = n.strip_suffix("-stable").unwrap_or(n);
    let mut parts = [0; 4];
    for (i, t) in n.split('.').enumerate() {
        if !t.bytes().all(|c| c.is_ascii_digit()) {
            return None;
        }
        *parts.get_mut(i)? = t.parse().ok()?
    }
    Some(parts)
}
pub(super) fn number(tag: &str) -> ResultOf<[u32; 4]> {
    version(tag).ok_or_else(|| "Нужна ручная проверка формата версии".into())
}
fn choose(entry: &App, current: &str, release: &serde_json::Value) -> ResultOf<Option<Package>> {
    let base = entry.windows_x64.as_ref().ok_or("Нет сборки для ОС")?;
    if release["draft"] != false || release["prerelease"] != false {
        return Err("Нет стабильного релиза".into());
    }
    let tag = release["tag_name"].as_str().ok_or("Нет версии")?;
    if current == tag || number(tag)? <= number(current)? {
        return Ok(None);
    }
    let name = base.file.replace(
        base.tag.trim_start_matches('v'),
        tag.trim_start_matches('v'),
    );
    let assets = release["assets"].as_array().ok_or("Нет файлов")?;
    let file = assets
        .iter()
        .find(|f| f["name"] == name)
        .ok_or("Нет совпадающей сборки")?;
    let sha = file["digest"]
        .as_str()
        .and_then(|s| s.strip_prefix("sha256:"))
        .filter(|s| s.len() == 64 && s.bytes().all(|x| x.is_ascii_hexdigit()))
        .ok_or("Нет SHA-256")?;
    let package = Package {
        direct: None,
        kind: None,
        entrypoint: None,
        file: name,
        tag: tag.into(),
        bytes: file["size"]
            .as_u64()
            .filter(|n| *n > 0)
            .ok_or("Нет размера")?,
        sha256: sha.to_lowercase(),
    };
    if file["browser_download_url"] != url(&entry.github, &package)? {
        return Err("Источник релиза изменился".into());
    }
    Ok(Some(package))
}
async fn latest(entry: &App, current: &str) -> ResultOf<Option<Package>> {
    if let Some(base) = &entry.windows_x64 {
        if base.direct.is_some() {
            if base.tag == current {
                return Ok(None);
            }
            return match (version(&base.tag), version(current)) {
                (Some(new), Some(old)) => Ok((new > old).then(|| base.clone())),
                _ => Err("Изменился формат версии. Требуется проверка".into()),
            };
        }
        if number(&base.tag)? > number(current)? {
            return Ok(Some(base.clone()));
        }
    }
    let response = reqwest::Client::builder()
        .user_agent("CheKakCraft")
        .timeout(std::time::Duration::from_secs(20))
        .build()
        .map_err(err)?
        .get(format!(
            "https://api.github.com/repos/{}/releases/latest",
            entry.github
        ))
        .send()
        .await
        .map_err(err)?
        .error_for_status()
        .map_err(err)?;
    choose(entry, current, &response.json().await.map_err(err)?)
}
pub fn states() -> ResultOf<BTreeMap<String, State>> {
    let root = root()?;
    let mut items = BTreeMap::new();
    for a in catalog().apps {
        let dir = root.join(&a.id);
        if dir.join("state.json").try_exists().map_err(err)? {
            items.insert(a.id, state(&dir)?);
        }
    }
    Ok(items)
}
#[cfg(unix)]
pub fn external() -> BTreeMap<String, String> {
    BTreeMap::new()
}
#[cfg(windows)]
pub fn external() -> BTreeMap<String, String> {
    use winreg::{enums::*, RegKey};
    let mut out = BTreeMap::new();
    let apps = catalog().apps;
    for hive in [HKEY_CURRENT_USER, HKEY_LOCAL_MACHINE] {
        for wow in [KEY_WOW64_32KEY, KEY_WOW64_64KEY] {
            let Ok(keys) = RegKey::predef(hive).open_subkey_with_flags(
                r"Software\Microsoft\Windows\CurrentVersion\Uninstall",
                KEY_READ | wow,
            ) else {
                continue;
            };
            for key in keys.enum_keys().flatten() {
                let Ok(k) = keys.open_subkey(&key) else {
                    continue;
                };
                let Ok(name) = k.get_value::<String, _>("DisplayName") else {
                    continue;
                };
                let Ok(v) = k.get_value::<String, _>("DisplayVersion") else {
                    continue;
                };
                let name = name.to_lowercase();
                if let Some(app) = apps
                    .iter()
                    .filter(|a| a.name.len() > 2)
                    .filter(|a| {
                        name.strip_prefix(&a.name.to_lowercase())
                            .is_some_and(|tail| {
                                tail.is_empty()
                                    || tail.starts_with(" (")
                                    || tail.starts_with(' ')
                                        && tail.trim().starts_with(|c: char| c.is_ascii_digit())
                            })
                    })
                    .max_by_key(|a| a.name.len())
                {
                    out.insert(app.id.clone(), v);
                }
            }
        }
    }
    out
}
pub async fn operate(id: &str, action: &str, enabled: bool) -> ResultOf<String> {
    let a = lookup(id)?;
    if action == "verify" {
        let dir = root()?.join(id);
        let s = state(&dir)?;
        let c = s.current.as_ref().ok_or("Не установлено")?;
        let path = executable(&storage(&dir, &s), c, &a)?;
        let expected = c.hash.clone();
        return tauri::async_runtime::spawn_blocking(move || {
            if hash(&path)? != expected {
                return Err("Контрольная сумма изменилась".into());
            }
            Ok("Файл запуска проверен · SHA-256".into())
        })
        .await
        .map_err(err)?;
    }
    let mut downloads = downloads()?;
    if destination()?.is_some() {
        downloads.push(id)
    }
    operate_in(&a, action, enabled, &root()?, &downloads).await
}
async fn operate_in(
    a: &App,
    action: &str,
    enabled: bool,
    root: &Path,
    downloads: &Path,
) -> ResultOf<String> {
    let id = a.id.as_str();
    let exe = a.exe.as_deref().ok_or("Нет правила portable")?;
    let dir = root.join(id);
    if a.windows_x64.as_ref().and_then(|p| p.kind.as_deref()) == Some("installer")
        && !matches!(action, "launch" | "folder")
    {
        return Err("Управление через системный установщик".into());
    }
    if action == "agent_install" && !state(&dir)?.agent {
        return Err("Требуется разрешение пользователя в CheKakCraft".into());
    }
    let _guard = lock(&dir)?;
    let mut s = state(&dir)?;
    if action == "restore" {
        let archived = s.archived.as_ref().ok_or("Нет архива")?;
        executable(&storage(&dir, &s), archived, a)?;
        s.current = s.archived.take();
        save(&dir, &s)?;
        return Ok("Восстановлено".into());
    }
    if action == "location" {
        if s.current.is_some() || s.archived.is_some() {
            return Err("Папка уже выбрана".into());
        }
        let Some(base) = rfd::FileDialog::new()
            .set_title(languages::label("chekakcraft_library_location"))
            .pick_folder()
        else {
            return Ok("Без изменений".into());
        };
        s.location = Some(base.join("CheKakCraft").join(&a.id));
        s.agent = false;
        save(&dir, &s)?;
        return Ok("Папка выбрана".into());
    }
    if action == "agent" {
        s.agent = enabled;
        save(&dir, &s)?;
        return Ok("Сохранено".into());
    }
    if action == "install" || action == "agent_install" {
        if s.archived.is_some() {
            return Err("Сначала восстановите программу в библиотеке".into());
        }
        if action == "agent_install" && !s.agent {
            return Err("Требуется разрешение пользователя в CheKakCraft".into());
        }
        if s.current.is_some() {
            return Ok("Уже установлено".into());
        }
        let p = a.windows_x64.as_ref().ok_or("Нет архива")?;
        #[cfg(not(test))]
        if s.location.is_none() && destination()?.is_some() {
            s.location = Some(default_apps()?.join(id))
        }
        let file = fetch(a, p, downloads.to_path_buf(), |_| {}).await?;
        #[cfg(windows)]
        windows_packages::prepare(p).await?;
        activate(&dir, &a, p, Path::new(&file), s)?;
        return Ok(format!("Установлено {}", p.tag));
    }
    let cur = s.current.as_ref().ok_or("Нет установки")?;
    let exe = &exe.replace("{tag}", &cur.tag);
    match action {
        "archive" => {
            if running(exe)? {
                return Err("Сначала закройте приложение".into());
            }
            s.archived = s.current.take();
            s.auto = false;
            s.agent = false;
        }
        "launch" | "folder" | "probe" => {
            let path = executable(&storage(&dir, &s), cur, a)?;
            if action == "folder" {
                open::that(path.parent().unwrap()).map_err(err)?;
            } else {
                if hash(&path)? != cur.hash {
                    return Err("EXE изменился с момента установки".into());
                }
                #[cfg(windows)]
                let path = PathBuf::from(
                    path.to_str()
                        .and_then(|v| v.strip_prefix(r"\\?\"))
                        .filter(|v| v.as_bytes().get(1) == Some(&b':') && v.len() < 250)
                        .map(std::ffi::OsStr::new)
                        .unwrap_or(path.as_os_str()),
                );
                let mut cmd = std::process::Command::new(&path);
                #[cfg(all(test, windows))]
                if id == "notepad-plus-plus" {
                    use std::os::windows::process::CommandExt;
                    cmd.args(["-multiInst", "-nosession", "Example.py"]);
                    cmd.creation_flags(0x08000000);
                }
                if id == "obs-studio" {
                    cmd.arg("--portable");
                }
                #[cfg(test)]
                if action == "probe" {
                    #[cfg(windows)]
                    {
                        use std::os::windows::process::CommandExt;
                        cmd.creation_flags(0x08000000);
                    }
                    let out = cmd
                        .current_dir(path.parent().unwrap())
                        .arg(if id == "rclone" {
                            "version"
                        } else {
                            "--version"
                        })
                        .output()
                        .map_err(err)?;
                    if !out.status.success() {
                        return Err(format!("Exit {}", out.status));
                    }
                    return Ok(String::from_utf8_lossy(&out.stdout)
                        .lines()
                        .next()
                        .unwrap_or("")
                        .to_string());
                }
                #[cfg(not(test))]
                if action == "probe" {
                    return Err("Unknown action".into());
                }
                let mut child = cmd
                    .stdin(std::process::Stdio::null())
                    .stdout(std::process::Stdio::null())
                    .stderr(std::process::Stdio::null())
                    .current_dir(path.parent().unwrap())
                    .spawn()
                    .map_err(err)?;
                #[cfg(test)]
                if id == "notepad-plus-plus" {
                    println!("test pid {}", child.id());
                    std::thread::sleep(std::time::Duration::from_secs(3));
                    assert_eq!(child.try_wait().unwrap(), None);
                }
                std::thread::spawn(move || {
                    let _ = child.wait();
                });
            }
            return Ok("app_opened".into());
        }
        "auto" => s.auto = enabled,
        "pin" => s.pinned = enabled,
        "rollback" => {
            if running(exe)? {
                return Err("waiting_for_exit".into());
            }
            executable(
                &storage(&dir, &s),
                s.previous.as_ref().ok_or("Нет предыдущей версии")?,
                &a,
            )?;
            std::mem::swap(&mut s.current, &mut s.previous);
            s.pinned = true;
        }
        "check" | "update" | "scheduled" => {
            let Some(p) = latest(&a, &cur.tag).await? else {
                return Ok("Актуально".into());
            };
            if s.pinned || action == "check" || action == "scheduled" && !s.auto {
                return Ok(format!("Доступно {}", p.tag));
            }
            if running(exe)? {
                return Err("waiting_for_exit".into());
            }
            if p.direct.is_none() {
                verify_terms(&a, &p.tag).await?
            }
            #[cfg(windows)]
            windows_packages::prepare(&p).await?;
            let cache = downloads.join(&a.id).join(&p.tag);
            let file = fetch(&a, &p, cache, |_| {}).await?;
            activate(&dir, &a, &p, Path::new(&file), s)?;
            return Ok(format!("Обновлено до {}", p.tag));
        }
        _ => return Err("Неизвестная операция".into()),
    }
    save(&dir, &s)?;
    Ok("Сохранено".into())
}
#[cfg(all(test, windows))]
mod tests {
    #[test]
    #[cfg(windows)]
    #[ignore]
    fn live_7z() {
        let a = lookup("lossless-cut").unwrap();
        let temp = tempfile::tempdir().unwrap();
        println!(
            "{}",
            tauri::async_runtime::block_on(operate_in(
                &a,
                "install",
                false,
                temp.path(),
                &PathBuf::from("target/live")
            ))
            .unwrap()
        );
    }
    #[test]
    #[ignore]
    fn live_cycle() {
        let old: BTreeMap<String, Package> =
            serde_json::from_str(include_str!("../tests/updates.json")).unwrap();
        for (id, p) in old {
            let tmp = tempfile::tempdir().unwrap();
            let root = tmp.path().join("library");
            let d = tmp.path().join("downloads");
            let mut a = lookup(&id).unwrap();
            let next = a.windows_x64.replace(p.clone()).unwrap();
            let run = |app: &App, op: &str| {
                let r =
                    tauri::async_runtime::block_on(operate_in(app, op, true, &root, &d)).unwrap();
                println!("{id} {op} {r}");
                r
            };
            run(&a, "install");
            assert!(run(&a, "probe").contains(p.tag.trim_start_matches('v')));
            a.windows_x64 = Some(next.clone());
            run(&a, "auto");
            run(&a, "scheduled");
            assert!(run(&a, "probe").contains(next.tag.trim_start_matches('v')));
            run(&a, "rollback");
            assert!(run(&a, "probe").contains(p.tag.trim_start_matches('v')));
        }
    }
    use super::*;
    use serde_json::json;
    #[test]
    fn release_policy() {
        let a = lookup("wordcraft").unwrap();
        let base = a.windows_x64.as_ref().unwrap();
        let name = "wordcraft-1.10.0-windows-x64-portable.zip";
        let mut r = json!({"tag_name":"v1.10.0","draft":false,"prerelease":false,
          "assets":[{"name":name,"size":128,"digest":format!("sha256:{}","a".repeat(64)),
          "browser_download_url":format!("https://github.com/storytold/wordcraft/releases/download/v1.10.0/{name}")}]});
        assert!(choose(&a, "v1.9.9", &r).unwrap().is_some());
        assert!(choose(&a, "v1.11.0", &r).unwrap().is_none());
        r["prerelease"] = json!(true);
        assert!(choose(&a, &base.tag, &r).is_err());
        r["prerelease"] = json!(false);
        r["assets"][0]["name"] = json!(name.replace("x64", "arm64"));
        assert!(choose(&a, &base.tag, &r).is_err());
        r["assets"][0]["name"] = json!(name);
        r["assets"][0]["digest"] = Value::Null;
        assert!(choose(&a, &base.tag, &r).is_err());
    }
    use serde_json::Value;
    fn fixture(path: &Path, name: &str, tag: &str) -> Package {
        let mut z = zip::ZipWriter::new(fs::File::create(path).unwrap());
        z.start_file(name, zip::write::SimpleFileOptions::default())
            .unwrap();
        let mut bytes = [0u8; 100];
        bytes[..2].copy_from_slice(b"MZ");
        bytes[60] = 64;
        bytes[64..70].copy_from_slice(b"PE\0\0\x64\x86");
        z.write_all(&bytes).unwrap();
        drop(z.finish().unwrap());
        Package {
            direct: None,
            kind: None,
            entrypoint: None,
            bytes: path.metadata().unwrap().len(),
            file: "test.zip".into(),
            tag: tag.into(),
            sha256: hash(path).unwrap(),
        }
    }
    #[test]
    fn managed_lifecycle() {
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let mut a = lookup("soundcraft").unwrap();
        a.exe = Some("test-chekakcraft.exe".into());
        let zip = root.join("test.zip");
        a.windows_x64 = Some(fixture(&zip, "app/test-chekakcraft.exe", "v1.0"));
        let call = |action, enabled| {
            tauri::async_runtime::block_on(operate_in(&a, action, enabled, root, root))
        };
        assert!(call("agent_install", false).is_err());
        call("agent", true).unwrap();
        call("agent_install", false).unwrap();
        let dir = root.join(&a.id);
        let s = state(&dir).unwrap();
        assert_eq!(s.current.as_ref().unwrap().tag, "v1.0");
        assert!(!s.auto);
        let mut bad = fixture(&zip, "other.exe", "v2.0");
        assert!(activate(&dir, &a, &bad, &zip, s.clone()).is_err());
        bad = fixture(&zip, "../escape.exe", "v2.0");
        assert!(activate(&dir, &a, &bad, &zip, s.clone()).is_err());
        assert!(!dir.join("escape.exe").exists());
        assert_eq!(state(&dir).unwrap().current.unwrap().tag, "v1.0");
        let p = fixture(&zip, "test-chekakcraft.exe", "v2.0");
        activate(&dir, &a, &p, &zip, s).unwrap();
        call("rollback", false).unwrap();
        let s = state(&dir).unwrap();
        assert_eq!(s.current.unwrap().tag, "v1.0");
        assert!(s.pinned);
        call("archive", false).unwrap();
        assert!(!state(&dir).unwrap().agent);
        assert!(call("agent_install", false).is_err());
        call("restore", false).unwrap();
        assert!(state(&dir).unwrap().current.is_some());
    }
    #[test]
    #[ignore = "Uses a local ZIP provided by CHEKAK_TEST_ARCHIVE"]
    fn real_portable() {
        let a = lookup("soundcraft").unwrap();
        let tmp = tempfile::tempdir().unwrap();
        let root = tmp.path();
        let archive = PathBuf::from(std::env::var_os("CHEKAK_TEST_ARCHIVE").unwrap());
        tauri::async_runtime::block_on(operate_in(
            &a,
            "install",
            false,
            root,
            archive.parent().unwrap(),
        ))
        .unwrap();
        let dir = root.join(&a.id);
        let s = state(&dir).unwrap();
        let i = s.current.unwrap();
        assert_eq!(hash(&executable(&dir, &i, &a).unwrap()).unwrap(), i.hash);
    }
}
#[test]
#[cfg(windows)]
#[ignore]
fn live_gui() {
    let a = lookup("notepad-plus-plus").unwrap();
    let dir = PathBuf::from("target/gui");
    let run = |op: &str| {
        tauri::async_runtime::block_on(operate_in(
            &a,
            op,
            false,
            &dir,
            &PathBuf::from("target/live"),
        ))
        .unwrap()
    };
    println!("{}", run("install"));
    let base = dir.join(&a.id);
    let exe = executable(&base, state(&base).unwrap().current.as_ref().unwrap(), &a).unwrap();
    let folder = exe.parent().unwrap();
    fs::write(folder.join("doLocalConf.xml"), "").unwrap();
    let example = folder.join("Example.py");
    fs::write(&example,"from pathlib import Path\nimport json\n\ndef alternatives(query):\n    data = json.loads(Path('catalog.json').read_text(encoding='utf-8'))\n    for app in data['apps']:\n        if query.lower() in app.get('alternative', '').lower():\n            yield app['name'], app['license']\n\nfor name, license_name in alternatives('Excel'):\n    print(name, license_name)\n").unwrap();
    println!("{}", run("launch"));
}
#[test]
#[cfg(windows)]
#[ignore]
fn live_studio() {
    let a = lookup(&std::env::var("STUDIO_TEST").unwrap_or("soundcraft".into())).unwrap();
    let dir = PathBuf::from("target/gui");
    for op in ["install", "launch"] {
        println!(
            "{}",
            tauri::async_runtime::block_on(operate_in(
                &a,
                op,
                false,
                &dir,
                &PathBuf::from("target/live")
            ))
            .unwrap()
        );
    }
}
#[test]
#[cfg(unix)]
#[ignore]
fn live_unix() {
    let mut a = lookup("rclone").unwrap();
    let old: serde_json::Value = serde_json::from_str(include_str!("../tests/unix.json")).unwrap();
    let key = store::snapshot()["target"].as_str().unwrap().to_string();
    let prev: Package = serde_json::from_value(old[&key].clone()).unwrap();
    let next = a.windows_x64.replace(prev.clone()).unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let run = |app: &App, op: &str| {
        tauri::async_runtime::block_on(operate_in(
            app,
            op,
            true,
            tmp.path(),
            &tmp.path().join("cache"),
        ))
        .unwrap()
    };
    run(&a, "install");
    assert!(run(&a, "probe").contains(&prev.tag));
    a.windows_x64 = Some(next.clone());
    run(&a, "auto");
    run(&a, "scheduled");
    assert!(run(&a, "probe").contains(&next.tag));
    run(&a, "rollback");
    assert!(run(&a, "probe").contains(&prev.tag));
}

#[test]
#[cfg(windows)]
#[ignore]
fn live_studio_cycle() {
    let old: BTreeMap<String, Package> =
        serde_json::from_str(include_str!("../tests/studio.json")).unwrap();
    for (id, p) in old {
        let mut a = lookup(&id).unwrap();
        let tmp = tempfile::tempdir().unwrap();
        let run = |app: &App, op: &str| {
            println!(
                "{id} {op} {}",
                tauri::async_runtime::block_on(operate_in(
                    app,
                    op,
                    true,
                    tmp.path(),
                    &PathBuf::from("target/live")
                ))
                .unwrap()
            )
        };
        let next = a.windows_x64.replace(p.clone()).unwrap();
        run(&a, "install");
        a.windows_x64 = Some(next.clone());
        run(&a, "auto");
        run(&a, "scheduled");
        let dir = tmp.path().join(&a.id);
        let current = state(&dir).unwrap().current.unwrap();
        assert_eq!(current.tag, next.tag);
        assert_eq!(
            hash(&executable(&dir, &current, &a).unwrap()).unwrap(),
            current.hash
        );
        run(&a, "rollback");
        assert_eq!(state(&dir).unwrap().current.unwrap().tag, p.tag);
    }
}

#[test]
#[cfg(windows)]
#[ignore = "Explicit local deployment to CHEKAK_DEPLOY, keeping the installed apps"]
fn deploy_windows() {
    let base = PathBuf::from(std::env::var_os("CHEKAK_DEPLOY").expect("Specify installation root"));
    assert!(base.is_absolute());
    let list = std::env::var("CHEKAK_IDS").unwrap_or_default();
    let entries =
        std::sync::Mutex::new(catalog().apps.into_iter().filter(|a| {
            a.exe.is_some() && (list.is_empty() || list.split(',').any(|i| i == a.id))
        }));
    let work = || loop {
        let Some(a) = entries.lock().unwrap().next() else {
            return;
        };
        let deploy = || -> ResultOf<String> {
            let root = root()?;
            let dir = root.join(&a.id);
            let target = base.join("Apps").join(&a.id);
            {
                let _guard = lock(&dir)?;
                let mut s = state(&dir)?;
                if s.current.is_none() && s.archived.is_none() && s.location.is_none() {
                    s.location = Some(target.clone());
                    save(&dir, &s)?;
                }
                if s.location != Some(target.clone()) {
                    return Err("Other library already configured".into());
                }
            }
            tauri::async_runtime::block_on(operate_in(
                &a,
                "install",
                false,
                &root,
                &base.join("Cache").join(&a.id),
            ))?;
            let cur = state(&dir)?.current.ok_or("Not installed")?;
            let path = executable(&target, &cur, &a)?;
            if hash(&path)? != cur.hash {
                return Err("Hash mismatch".into());
            }
            Ok(path.display().to_string())
        };
        println!("DEPLOY {} {:?}", a.id, deploy());
    };
    std::thread::scope(|s| {
        for _ in 0..4 {
            s.spawn(work);
        }
    });
}

#[test]
#[cfg(windows)]
#[ignore = "Adopt verified deployment from CHEKAK_DEPLOY"]
fn import_staged() {
    let base = PathBuf::from(std::env::var_os("CHEKAK_DEPLOY").unwrap());
    let dest = root().unwrap().with_file_name("destination.json");
    if !dest.exists() {
        fs::write(&dest, serde_json::to_string(&base).unwrap()).unwrap()
    }
    assert_eq!(destination().unwrap().unwrap(), base);
    for a in catalog().apps {
        let Some(p) = a.windows_x64.as_ref() else {
            continue;
        };
        if p.direct.is_none() || a.exe.is_none() {
            continue;
        }
        let adopt = || -> ResultOf<PathBuf> {
            let root = root()?;
            let dir = root.join(&a.id);
            let _guard = lock(&dir)?;
            let mut s = state(&dir)?;
            let target = base.join("Apps").join(&a.id);
            if let Some(cur) = s.current.as_ref() {
                let path = executable(&storage(&dir, &s), cur, &a)?;
                if hash(&path)? != cur.hash {
                    return Err("Changed file".into());
                }
                return Ok(path);
            }
            if s.archived.is_some() || s.location.is_some() {
                return Err("Other profile".into());
            }
            let folder = format!("release-{}", &p.sha256[..12]);
            let folder_path = target.join(&folder);
            let rel = match a.id.as_str() {
                "powertoys" => PathBuf::from("LocalApp/PowerToys/PowerToys.exe"),
                "gimp" => PathBuf::from("bin/gimp-3.2.exe"),
                _ => windows_packages::relative(p)?,
            };
            validate(&folder_path, rel.clone())?;
            let installed = Installed {
                hash: hash(&folder_path.join(&rel))?,
                tag: p.tag.clone(),
                folder,
                executable: rel,
            };
            let path = executable(&target, &installed, &a)?;
            s.current = Some(installed);
            s.location = Some(target);
            save(&dir, &s)?;
            Ok(path)
        };
        println!("IMPORT {} {:?}", a.id, adopt());
    }
}

#[test]
#[cfg(windows)]
#[ignore = "Rehearse deployment with real signed catalog packages"]
fn live_windows_profiles() {
    let ids = std::env::var("CHEKAK_IDS")
        .unwrap_or("windirstat,crystaldiskinfo,winscp,freerdp,smartmontools".into());
    for id in ids.split(',') {
        let a = lookup(id).unwrap();
        let tmp = tempfile::tempdir().unwrap();
        let downloads = downloads().unwrap().join(id);
        let result = tauri::async_runtime::block_on(operate_in(
            &a,
            "install",
            false,
            tmp.path(),
            &downloads,
        ));
        println!("{id} {result:?}");
        result.unwrap();
        let dir = tmp.path().join(id);
        let s = state(&dir).unwrap();
        let v = s.current.as_ref().unwrap();
        assert_eq!(hash(&executable(&dir, v, &a).unwrap()).unwrap(), v.hash)
    }
}
