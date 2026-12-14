use serde_json::Value;
use std::sync::{LazyLock, RwLock};

static PACKS: LazyLock<Value> = LazyLock::new(|| {
    serde_json::from_str(include_str!(concat!(env!("OUT_DIR"), "/languages.json"))).unwrap()
});
static BINDINGS: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(include_str!("../ui/locales/bindings.json")).unwrap());
static DESKTOP: RwLock<String> = RwLock::new(String::new());

pub fn pack(code: &str) -> &'static Value {
    PACKS.get(code).unwrap_or(&PACKS["en"])
}
pub fn translate<'a>(code: &str, original: &'a str) -> &'a str {
    BINDINGS
        .as_object()
        .unwrap()
        .iter()
        .find(|(_, v)| v.as_str() == Some(original))
        .and_then(|(key, _)| pack(code)[key].as_str())
        .unwrap_or(original)
}
static PREFIXES: LazyLock<Value> =
    LazyLock::new(|| serde_json::from_str(include_str!("../ui/locales/prefixes.json")).unwrap());

pub fn message(code: &str, text: &str) -> String {
    let labels = pack(code);
    let key = match text {
        "app_opened" => "opened",
        "waiting_for_exit" => "waitClose",
        _ => "",
    };
    if let Some(value) = labels[key].as_str() {
        return value.to_owned();
    }
    for (key, prefix) in PREFIXES.as_object().unwrap() {
        if let Some(value) = text.strip_prefix(prefix.as_str().unwrap()) {
            return format!("{} · {value}", labels[key].as_str().unwrap());
        }
    }
    let translated = translate(code, text);
    if translated != text || code == "ru" {
        return translated.into();
    }
    if text.contains("http") || text.contains("request") {
        return labels["networkError"].as_str().unwrap().into();
    }
    if text.chars().any(|c| ('\u{0400}'..='\u{04ff}').contains(&c)) {
        return labels["systemError"].as_str().unwrap().into();
    }
    text.into()
}

pub fn label(key: &str) -> String {
    let lang = DESKTOP.read().unwrap();
    pack(&lang)[key].as_str().unwrap_or(key).to_owned()
}

#[tauri::command]
pub fn set_language(app: tauri::AppHandle, code: String) -> Result<(), String> {
    if PACKS.get(&code).is_none() {
        return Err("Unsupported locale".into());
    }
    *DESKTOP.write().map_err(|e| e.to_string())? = code;
    if let Some(tray) = app.tray_by_id("main-tray") {
        let menu = tauri::menu::MenuBuilder::new(&app)
            .text("open", label("open_chekakcraft"))
            .text("quit", label("quit"))
            .build()
            .map_err(|e| e.to_string())?;
        tray.set_menu(Some(menu)).map_err(|e| e.to_string())?;
    }
    Ok(())
}

pub fn catalog(code: &str) -> Value {
    let mut data = crate::store::snapshot();
    for a in data["apps"].as_array_mut().unwrap() {
        let id = a["id"].as_str().unwrap().to_owned();
        for (field, prefix) in [
            ("description", "app"),
            ("note", "note"),
            ("windowsNote", "windowsNote"),
        ] {
            if !a[field].is_string() {
                continue;
            }
            let key = if field == "note" && a["note"] == a["windowsNote"] {
                format!("windowsNote_{id}")
            } else {
                format!("{prefix}_{id}")
            };
            if let Some(v) = pack(code).get(&key) {
                a[field] = v.clone()
            }
        }
        if a["alternative"] == "Проводник" {
            a["alternative"] = pack(code)["explorer"].clone();
        }
        if let Some(category) = a["category"].as_str() {
            a["category"] = Value::from(translate(code, category));
        }
    }
    data
}
pub fn roles(code: &str) -> Vec<Value> {
    let mut roles: Vec<Value> = serde_json::from_str(include_str!("../ui/profiles.json")).unwrap();
    for role in &mut roles {
        let original = role["name"].as_str().unwrap();
        let label = translate(code, original).to_owned();
        role["aliases"] = Value::from(format!(
            "{} {}",
            original,
            role["aliases"].as_str().unwrap_or_default()
        ));
        role["name"] = Value::from(label);
    }
    roles
}
