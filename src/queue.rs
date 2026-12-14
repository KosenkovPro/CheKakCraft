use super::*;
use serde_json::{json, Value};
use std::{fs, path::Path, time::Duration};
type R<T> = Result<T, String>;
fn err(e: impl std::fmt::Display) -> String {
    e.to_string()
}
fn root() -> R<PathBuf> {
    #[cfg(test)]
    {
        return Ok(std::env::temp_dir().join(format!("chekak-test-{}", std::process::id())));
    }
    #[cfg(not(test))]
    Ok(library::downloads()?.join(".queue"))
}
#[tauri::command]
pub fn parallelism(limit: Option<usize>) -> R<usize> {
    let dir = root()?;
    fs::create_dir_all(&dir).map_err(err)?;
    let path = dir.join("parallel");
    if let Some(n) = limit {
        if !(1..=16).contains(&n) {
            return Err("Допустимо от 1 до 16".into());
        }
        write(&path, &json!(n))?
    }
    Ok(fs::read_to_string(path)
        .ok()
        .and_then(|s| s.parse::<usize>().ok())
        .unwrap_or(4)
        .clamp(1, 16))
}
fn lock(path: &Path) -> R<fs::File> {
    let f = fs::OpenOptions::new()
        .create(true)
        .truncate(false)
        .read(true)
        .write(true)
        .open(path)
        .map_err(err)?;
    f.try_lock().map_err(|_| "Загрузка уже запущена")?;
    Ok(f)
}
fn write(path: &Path, v: &Value) -> R<()> {
    let mut t = tempfile::NamedTempFile::new_in(path.parent().unwrap()).map_err(err)?;
    serde_json::to_writer(&mut t, v).map_err(err)?;
    t.persist(path).map_err(err)?;
    Ok(())
}
pub fn jobs() -> R<Vec<Value>> {
    let dir = root()?;
    fs::create_dir_all(&dir).map_err(err)?;
    let mut out = vec![];
    for item in fs::read_dir(&dir).map_err(err)?.flatten() {
        let path = item.path();
        if path.extension().is_some_and(|s| s == "json") {
            if let Ok(mut j) = serde_json::from_slice::<Value>(&fs::read(&path).unwrap_or_default())
            {
                if j.is_object() {
                    let unfinished = matches!(
                        j["state"].as_str(),
                        Some("running" | "queued" | "paused" | "source")
                    );
                    j["active"] = json!(unfinished && lock(&path.with_extension("lock")).is_err());
                    out.push(j)
                }
            }
        }
    }
    Ok(out)
}
pub fn control(id: &str, action: &str) -> R<()> {
    lookup(id)?;
    if !matches!(action, "pause" | "resume" | "cancel") {
        return Err("Нет команды".into());
    }
    let dir = root()?;
    let path = dir.join(format!("{id}.json"));
    let flag = path.with_extension("control");
    fs::write(&flag, action).map_err(err)?;
    if let Ok(_guard) = lock(&path.with_extension("lock")) {
        let mut job: Value = serde_json::from_slice(&fs::read(&path).map_err(err)?).map_err(err)?;
        if job["state"] == "done" {
            return Ok(());
        }
        if action == "cancel" {
            if let Some(p) = lookup(id)?.windows_x64.filter(|p| job["sha"] == p.sha256) {
                let dir = library::downloads()?;
                let dir = if library::destination()?.is_some() {
                    dir.join(id)
                } else {
                    dir
                };
                let part = dir.join(format!("{}.part", p.sha256));
                if part.exists() {
                    fs::remove_file(part).map_err(err)?
                }
            }
        }
        job["state"] = json!(match action {
            "pause" => "paused",
            "cancel" => "cancelled",
            _ => "queued",
        });
        write(&path, &job)?;
    }
    Ok(())
}
pub async fn fetch(entry: &App, p: &Package, dir: PathBuf, progress: impl Fn(u64)) -> R<String> {
    let source = url(&entry.github, p)?;
    let base = root()?;
    fs::create_dir_all(&base).map_err(err)?;
    let path = base.join(format!("{}.json", entry.id));
    let flag = path.with_extension("control");
    let guard_path = path.with_extension("lock");
    let _guard = match lock(&guard_path) {
        Ok(g) => g,
        Err(_) => {
            tokio::time::sleep(Duration::from_millis(50)).await;
            lock(&guard_path)?
        }
    };
    fs::write(&flag, "resume").map_err(err)?;
    let mut job = json!({"id":entry.id,"file":p.file,"sha":p.sha256,"total":p.bytes,"bytes":0,"state":"queued"});
    write(&path, &job)?;
    let part = dir.join(format!("{}.part", p.sha256));
    let dest = dir.join(&p.file);
    #[cfg(not(test))]
    let dest = if entry.id != "chekakcraft" && !entry.github.is_empty() && !dest.exists() {
        downloads::existing(entry, p).unwrap_or(dest)
    } else {
        dest
    };
    let mut slot = None;
    let result: R<()> = async {
        fs::create_dir_all(&dir).map_err(err)?;
        if dest.exists() {
            check_file(&dest, p)?;
            return Ok(());
        }
        let mut total = part.metadata().map(|m| m.len()).unwrap_or_default();
        if total >= p.bytes {
            if check_file(&part, p).is_ok() {
                return publish(&part, &dest, p);
            }
            fs::remove_file(&part).map_err(err)?;
            total = 0
        }
        let mut last = Instant::now();
        let mut stream: Option<reqwest::Response> = None;
        let mut file = None;
        loop {
            if stream.is_none() || last.elapsed().as_millis() > 250 {
                let control = fs::read_to_string(&flag).unwrap_or_default();
                if control == "cancel" {
                    drop(file.take());
                    if part.exists() {
                        fs::remove_file(&part).map_err(err)?
                    }
                    return Err("Отменено".into());
                }
                let paused = control == "pause";
                if paused {
                    slot = None;
                    stream = None;
                    file = None
                } else if slot.is_none() {
                    slot = (0..parallelism(None)?)
                        .find_map(|i| lock(&base.join(format!("slot{i}"))).ok())
                }
                job["state"] = json!(if paused {
                    "paused"
                } else if slot.is_none() {
                    "queued"
                } else {
                    "running"
                });
                job["bytes"] = json!(total);
                write(&path, &job)?;
                progress(total);
                last = Instant::now();
                if slot.is_none() {
                    tokio::time::sleep(Duration::from_millis(400)).await;
                    continue;
                }
            }
            if stream.is_none() {
                let mut request = reqwest::Client::builder()
                    .https_only(true)
                    .user_agent("CheKakCraft")
                    .connect_timeout(Duration::from_secs(20))
                    .read_timeout(Duration::from_secs(60))
                    .build()
                    .map_err(err)?
                    .get(&source);
                if total > 0 {
                    request = request.header("Range", format!("bytes={total}-"))
                }
                let response = request
                    .send()
                    .await
                    .and_then(|r| r.error_for_status())
                    .map_err(|e| err(e.without_url()))?;
                if response.status() == 206 {
                    let range = format!("bytes {}-{}/{}", total, p.bytes - 1, p.bytes);
                    if response
                        .headers()
                        .get("content-range")
                        .and_then(|v| v.to_str().ok())
                        != Some(&range)
                    {
                        return Err("Неверный диапазон HTTP".into());
                    }
                } else if response.status() == 200 {
                    total = 0
                } else {
                    return Err("Неожиданный ответ".into());
                }
                if part.is_symlink() {
                    return Err("Недопустимый путь".into());
                }
                file = Some(
                    fs::OpenOptions::new()
                        .create(true)
                        .write(true)
                        .truncate(total == 0)
                        .append(total > 0)
                        .open(&part)
                        .map_err(err)?,
                );
                stream = Some(response);
            }
            let Some(chunk) = stream
                .as_mut()
                .unwrap()
                .chunk()
                .await
                .map_err(|e| err(e.without_url()))?
            else {
                break;
            };
            total += chunk.len() as u64;
            if total > p.bytes {
                return Err("Превышен размер".into());
            }
            file.as_mut().unwrap().write_all(&chunk).map_err(err)?;
        }
        file.take().unwrap().sync_all().map_err(err)?;
        if total != p.bytes {
            return Err("Загрузка прервалась".into());
        }
        if let Err(e) = check_file(&part, p) {
            let _ = fs::remove_file(&part);
            return Err(e);
        }
        publish(&part, &dest, p)
    }
    .await;
    match &result {
        Ok(()) => {
            if entry.id != "chekakcraft"
                && !entry.github.is_empty()
                && p.kind.as_deref() != Some("wsl")
                && downloads::settings()?.sources
            {
                job["state"] = json!("source");
                job["bytes"] = json!(p.bytes);
                write(&path, &job)?;
                match downloads::source(entry, &p.tag).await {
                    Ok(path) => job["sourcePath"] = json!(path),
                    Err(e) => job["sourceError"] = json!(e),
                }
            }
            job["state"] = json!("done");
            job["bytes"] = json!(p.bytes);
            job["path"] = json!(dest)
        }
        Err(e) => {
            job["state"] = json!(if e == "Отменено" {
                "cancelled"
            } else {
                "error"
            });
            job["error"] = json!(e)
        }
    }
    write(&path, &job)?;
    result?;
    Ok(dest.display().to_string())
}
fn publish(part: &Path, dest: &Path, p: &Package) -> R<()> {
    if let Err(e) = fs::hard_link(part, dest) {
        if dest.exists() {
            check_file(dest, p)?;
        } else {
            return Err(err(e));
        }
    }
    fs::remove_file(part).map_err(err)
}
#[test]
#[ignore]
fn live_pause() {
    let a = lookup("rclone").unwrap();
    let p = a.windows_x64.as_ref().unwrap();
    let tmp = tempfile::tempdir().unwrap();
    let dir = tmp.path().to_path_buf();
    let worker = std::thread::spawn(|| {
        for _ in 0..400 {
            std::thread::sleep(Duration::from_millis(100));
            if let Some(j) = jobs()
                .unwrap()
                .iter()
                .find(|j| j["id"] == "rclone" && j["state"] == "paused")
            {
                println!("Paused at {}", j["bytes"]);
                assert!(j["bytes"].as_u64().unwrap() > 0);
                control("rclone", "resume").unwrap();
                return;
            }
        }
        let _ = control("rclone", "cancel");
        panic!("No pause")
    });
    let once = std::sync::atomic::AtomicBool::new(false);
    let path = tauri::async_runtime::block_on(fetch(&a, p, dir, |n| {
        if n > 0 && !once.swap(true, std::sync::atomic::Ordering::SeqCst) {
            control("rclone", "pause").unwrap()
        }
    }))
    .unwrap();
    worker.join().unwrap();
    check_file(Path::new(&path), p).unwrap();
}
