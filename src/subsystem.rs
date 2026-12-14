//! Optional Linux desktop applications via WSLg. Never use the default distribution.
use super::*;
use std::{os::windows::process::CommandExt, process::Command};
use winreg::{enums::HKEY_CURRENT_USER, RegKey};
type R<T> = Result<T, String>;
const DISTRO: &str = "CheKakCraft-OSS";
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn path() -> R<PathBuf> {
    Ok(library::destination()?
        .unwrap_or(library::root()?.with_file_name("Support"))
        .join("WSL"))
}
fn registered() -> R<bool> {
    let Ok(key) = RegKey::predef(HKEY_CURRENT_USER)
        .open_subkey(r"Software\Microsoft\Windows\CurrentVersion\Lxss")
    else {
        return Ok(false);
    };
    for id in key.enum_keys().flatten() {
        let item = key.open_subkey(id).map_err(err)?;
        if item
            .get_value::<String, _>("DistributionName")
            .unwrap_or_default()
            == DISTRO
        {
            let stored = PathBuf::from(item.get_value::<String, _>("BasePath").map_err(err)?);
            if stored.canonicalize().map_err(err)? != path()?.canonicalize().map_err(err)? {
                return Err("Папка WSL не совпадает с библиотекой".into());
            }
            return Ok(true);
        }
    }
    Ok(false)
}
fn wsl() -> R<Command> {
    let mut c = Command::new(
        PathBuf::from(std::env::var_os("SystemRoot").ok_or("Нет Windows")?)
            .join("System32/wsl.exe"),
    );
    c.creation_flags(0x08000000);
    Ok(c)
}
fn linux(user: &str) -> R<Command> {
    let mut c = wsl()?;
    c.args(["-d", DISTRO, "-u", user, "--cd", "~", "--exec"]);
    Ok(c)
}
fn run(c: &mut Command) -> R<String> {
    let output = c.output().map_err(err)?;
    if !output.status.success() {
        return Err(format!(
            "WSLg · {} · {}",
            output.status,
            String::from_utf8_lossy(&output.stderr)
                .chars()
                .take(350)
                .collect::<String>()
        ));
    }
    Ok(String::from_utf8_lossy(&output.stdout).trim().to_owned())
}
pub fn receipts() -> serde_json::Value {
    let mut result = serde_json::json!({});
    if registered().unwrap_or(false) {
        for id in ["ardour", "remmina"] {
            if let Ok(v) = std::fs::read_to_string(path().unwrap().join(format!("{id}.version"))) {
                result[id] = serde_json::json!(v.trim())
            }
        }
    }
    result
}
pub async fn manage(id: &str, action: &str) -> R<String> {
    let apt = match id {
        "ardour" => "ardour",
        "remmina" => "remmina remmina-plugin-rdp remmina-plugin-vnc",
        _ => return Err("Нет профиля WSLg".into()),
    };
    static GUARD: tokio::sync::Mutex<()> = tokio::sync::Mutex::const_new(());
    let _guard = GUARD.lock().await;
    let dir = path()?;
    if !registered()? {
        if action != "install" {
            return Err("Сначала установите через WSLg".into());
        }
        if dir.exists() {
            return Err("Папка WSL уже занята".into());
        }
        let a = lookup(id)?;
        let p = a.windows_x64.as_ref().ok_or("Нет образа")?;
        let file = fetch(&a, p, library::downloads()?.join(id), |_| {}).await?;
        let _guard = check_file(std::path::Path::new(&file), p)?;
        run(wsl()?
            .args(["--import", DISTRO])
            .arg(&dir)
            .arg(file)
            .args(["--version", "2"]))?;
        if !registered()? {
            return Err("Не удалось зарегистрировать среду".into());
        }
    }
    if action == "launch" {
        let app = if id == "ardour" { "ardour" } else { "remmina" };
        let mut child = linux("craft")?
            .args(["dbus-run-session", "--", app])
            .spawn()
            .map_err(err)?;
        std::thread::spawn(move || {
            let _ = child.wait();
        });
        return Ok("app_opened".into());
    }
    if action == "install" {
        let setup=format!("set -e; id -u craft >/dev/null 2>&1 || useradd -m -s /bin/bash craft; export DEBIAN_FRONTEND=noninteractive; apt-get update; apt-get -y --no-install-recommends install dbus-daemon dbus-x11 ca-certificates fonts-dejavu-core {apt}");
        run(linux("root")?.args(["/bin/sh", "-c", &setup]))?;
    } else if action != "verify" {
        return Err("Операция WSLg недоступна".into());
    }
    let row = run(linux("craft")?.args(["dpkg-query", "-W", id]))?;
    let version = row
        .split_whitespace()
        .nth(1)
        .ok_or("Нет установленной версии")?;
    std::fs::write(dir.join(format!("{id}.version")), version).map_err(err)?;
    Ok(format!("WSLg · {version}"))
}
#[test]
#[ignore]
fn detect_subsystem() {
    for id in ["ardour", "remmina"] {
        println!(
            "{id} {}",
            tauri::async_runtime::block_on(manage(id, "verify")).unwrap()
        )
    }
}
