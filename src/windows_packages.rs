//! Windows packages with a fixed origin and relative executable in the signed catalog.
use super::*;
use std::{
    fs,
    os::windows::process::CommandExt,
    path::{Component, Path},
    process::Command,
};
type R<T> = Result<T, String>;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn run(cmd: &mut Command) -> R<()> {
    let status = cmd
        .creation_flags(0x08000000)
        .stdin(std::process::Stdio::null())
        .stdout(std::process::Stdio::null())
        .status()
        .map_err(err)?;
    if !status.success() {
        return Err(format!("Распаковка завершилась с кодом {status}"));
    }
    Ok(())
}
fn check(path: &Path, expected: &str) -> R<()> {
    if library::hash(path)?.eq_ignore_ascii_case(expected) {
        Ok(())
    } else {
        Err("Контрольная сумма инструмента не совпала".into())
    }
}
fn tools() -> R<PathBuf> {
    Ok(library::destination()?
        .unwrap_or(library::root()?.with_file_name("Support"))
        .join("Tools"))
}
fn tool(kind: &str) -> R<PathBuf> {
    let root = tools()?;
    if kind == "inno" {
        let exe = root.join("innounp/innounp.exe");
        check(
            &exe,
            "6AC216DA1F7AF80A5825E9CE32810FB0115E461884D27125E1F4488E094BC0EE",
        )?;
        Ok(exe)
    } else {
        let exe = root.join("7zip/7z.exe");
        check(
            &exe,
            "DC0493429FE28136FCB177A0E77C9875CBB3B0BFF5F2F8EEBA4DF302E98CEF76",
        )?;
        check(
            &root.join("7zip/7z.dll"),
            "500DB9EB17F3C21B729BA41DD02ECFE1823DA05028C7E4BA129084CC74CC364E",
        )?;
        Ok(exe)
    }
}
async fn dependency(key: &str) -> R<PathBuf> {
    let mut files: std::collections::BTreeMap<String, Package> =
        serde_json::from_str(include_str!("windows-tools.json")).map_err(err)?;
    let p = files.remove(key).ok_or("Нет инструмента")?;
    let a = App {
        id: format!("tool-{key}"),
        name: key.into(),
        github: String::new(),
        exe: None,
        source: None,
        official: None,
        license_url: String::new(),
        license_sha: None,
        windows_x64: None,
        installers: vec![],
    };
    let path = PathBuf::from(fetch(&a, &p, library::downloads()?.join(key), |_| {}).await?);
    check_file(&path, &p)?;
    Ok(path)
}
pub async fn prepare(p: &Package) -> R<()> {
    let kind = p.kind.as_deref().unwrap_or("");
    if p.direct.is_none()
        || matches!(
            kind,
            "msi" | "wix" | "portable" | "standalone" | "installer"
        )
    {
        return Ok(());
    }
    static GUARD: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let _guard = GUARD.lock().await;
    if tool(kind).is_ok() {
        return Ok(());
    }
    let dir = tools()?;
    fs::create_dir_all(&dir).map_err(err)?;
    let stage = tempfile::tempdir_in(&dir).map_err(err)?;
    if kind == "inno" {
        let zip = dependency("innounp").await?;
        let mut archive = zip::ZipArchive::new(fs::File::open(zip).map_err(err)?).map_err(err)?;
        let mut exe = archive.by_name("innounp.exe").map_err(err)?;
        let mut output = fs::File::create_new(stage.path().join("innounp.exe")).map_err(err)?;
        std::io::copy(&mut exe, &mut output).map_err(err)?;
        drop(output);
        fs::rename(stage.path(), dir.join("innounp")).map_err(err)?;
    } else {
        let helper = dependency("7zr").await?;
        let archive = dependency("7z").await?;
        run(Command::new(helper)
            .arg("x")
            .arg("-y")
            .arg(format!("-o{}", stage.path().display()))
            .arg(archive)
            .args(["7z.exe", "7z.dll"]))?;
        fs::rename(stage.path(), dir.join("7zip")).map_err(err)?;
    }
    tool(kind).map(|_| ())
}
pub fn relative(p: &Package) -> R<PathBuf> {
    let rel = PathBuf::from(p.entrypoint.as_deref().ok_or("Нет профиля запуска")?);
    if !rel.to_string_lossy().to_lowercase().ends_with(".exe")
        || rel.to_string_lossy().contains(':')
        || rel.components().any(|c| !matches!(c, Component::Normal(_)))
    {
        return Err("Путь запуска недопустим".into());
    }
    Ok(rel)
}
pub fn extract(p: &Package, source: &Path, out: &Path) -> R<PathBuf> {
    let rel = relative(p)?;
    let kind = p.kind.as_deref().ok_or("Нет формата")?;
    match kind {
        "standalone" | "portable" => {
            fs::copy(source, out.join(&rel)).map_err(err)?;
        }
        "wix" | "msi" => {
            static MSI: std::sync::Mutex<()> = std::sync::Mutex::new(());
            let _guard = MSI.lock().map_err(err)?;
            let system = PathBuf::from(std::env::var_os("SystemRoot").ok_or("Нет Windows")?);
            run(Command::new(system.join("System32/msiexec.exe"))
                .arg("/a")
                .arg(source)
                .arg("/qn")
                .arg("/norestart")
                .arg(format!("TARGETDIR={}", out.display())))?
        }
        "inno" => run(Command::new(tool(kind)?)
            .args(["-x", "-y"])
            .arg(format!("-d{}", out.display()))
            .arg(source)
            .arg(r"{app}\*"))?,
        "zip" | "7z" | "exe" | "nullsoft" | "msix" => {
            let seven = tool(kind)?;
            let unpack = |archive: &Path, dest: &Path| {
                run(Command::new(&seven)
                    .args(["x", "-y"])
                    .arg(format!("-o{}", dest.display()))
                    .arg(archive))
            };
            unpack(source, out)?;
            if rel.starts_with("payload") {
                let mut stack = vec![out.to_owned()];
                let mut matched = false;
                while let Some(dir) = stack.pop() {
                    for item in fs::read_dir(dir).map_err(err)? {
                        let item = item.map_err(err)?;
                        let ty = item.file_type().map_err(err)?;
                        if ty.is_dir() {
                            stack.push(item.path())
                        } else if ty.is_file()
                            && matches!(
                                item.file_name().to_string_lossy().as_ref(),
                                "app-64.7z"
                                    | "app-x64.7z"
                                    | "chrome.7z"
                                    | "kdenlive-release_26.08-13991-windows-mingw-x86_64.7z"
                            )
                        {
                            unpack(&item.path(), &out.join("payload"))?;
                            matched = true;
                            break;
                        }
                    }
                    if matched {
                        break;
                    }
                }
            }
        }
        _ => return Err("Требуется системная установка".into()),
    }
    if !out
        .join(&rel)
        .canonicalize()
        .map_err(err)?
        .starts_with(out.canonicalize().map_err(err)?)
    {
        return Err("Недопустимый путь запуска".into());
    }
    library::validate(out, rel)
}

#[test]
fn routes() {
    let mut count = [0; 3];
    for a in catalog().apps {
        let p = a.windows_x64.as_ref().unwrap();
        match p.kind.as_deref() {
            Some("installer") => {
                assert_eq!(a.installers.len(), 1);
                count[1] += 1
            }
            Some("wsl") => {
                assert!(a.exe.is_none());
                count[2] += 1
            }
            _ => {
                assert!(a.exe.is_some());
                if p.direct.is_some() {
                    assert_eq!(
                        relative(p).unwrap().file_name().unwrap().to_str(),
                        a.exe.as_deref()
                    )
                }
                count[0] += 1
            }
        }
    }
    assert_eq!(count, [106, 4, 2]);
    let mut p = lookup("winscp").unwrap().windows_x64.unwrap();
    p.entrypoint = Some("../bad.exe".into());
    assert!(relative(&p).is_err());
    p.direct = Some("https://example.com/other.zip".into());
    assert!(url("ignored", &p).is_err());
}
