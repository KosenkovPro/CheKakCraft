use crate::{library, transfer};
use serde_json::{json, Value};
use std::io::{BufRead, Write};

fn tools() -> Vec<Value> {
    [
        ("list_downloads","Статус общей очереди загрузок",""),
        ("list_professions","Профессии и наборы",""),
        ("search_apps","Поиск программы по задаче, названию или альтернативе","query"),
        ("get_app","Сведения о приложении, лицензии и пакете для текущей ОС","id"),
        ("plan_profession","Подбор инструментов для профессии, по умолчанию Senior","profession"),
        ("list_installed","Версии программ библиотеки и найденных в Windows",""),
        ("check_updates","Проверить обновления portable-программы без установки","id"),
        ("queue_download","Добавить файл в очередь и вернуть управление. Сохраняйте соединение до завершения.","id"),
        ("download_app","Скачать проверяемый архив из каталога в папку загрузок","id"),
        ("install_app","Установить portable без запуска, только если пользователь заранее разрешил это в интерфейсе","id"),
    ].into_iter().map(|(name,description,param)|{
        let schema=if param.is_empty(){json!({"type":"object","properties":{},"additionalProperties":false})}else{
            let mut s=json!({"type":"object","properties":{(param):{"type":"string","minLength":1}},"required":[param],"additionalProperties":false});
            if param=="profession"{s["properties"]["level"]=json!({"type":"string","enum":["Junior","Middle","Senior"],"default":"Senior"})}
            s
        };
        json!({"name":name,"description":description,"inputSchema":schema})
    }).collect()
}
fn summary(a: &Value) -> Value {
    json!({"id":a["id"],"name":a["name"],"task":a["description"],"license":a["license"],"bytes":a["windows_x64"]["bytes"],"portable":a["exe"].is_string()&&a["windows_x64"]["kind"]!="installer","method":a["windows_x64"]["kind"],"platformNote":a["windowsNote"]})
}
async fn call(name: &str, args: &Value) -> Result<Value, String> {
    let tool = tools()
        .into_iter()
        .find(|t| t["name"] == name)
        .ok_or("Неизвестный инструмент")?;
    let schema = &tool["inputSchema"];
    for (key, value) in args.as_object().ok_or("Ожидался объект")? {
        if schema["properties"].get(key).is_none() || !value.is_string() {
            return Err("Недопустимый параметр".into());
        }
    }
    let param = |key: &str| {
        args[key]
            .as_str()
            .map(str::trim)
            .filter(|s| !s.is_empty())
            .ok_or_else(|| format!("Укажите {key}"))
    };
    let data = crate::store::snapshot();
    let apps = data["apps"].as_array().unwrap();
    match name {
        "list_downloads" => Ok(json!(crate::queue::jobs()?)),
        "list_professions" => {
            Ok(serde_json::from_str(include_str!("../ui/profiles.json")).unwrap())
        }
        "search_apps" => {
            let query = param("query")?.to_lowercase();
            Ok(Value::Array(
                apps.iter()
                    .filter(|a| {
                        let s = [
                            "id",
                            "name",
                            "description",
                            "category",
                            "alternative",
                            "keywords",
                            "license",
                        ]
                        .map(|k| a[k].as_str().unwrap_or(""))
                        .join(" ")
                        .to_lowercase();
                        query.split_whitespace().all(|q| s.contains(q))
                    })
                    .map(summary)
                    .collect(),
            ))
        }
        "plan_profession" => {
            let q = param("profession")?.to_lowercase();
            let level = args["level"].as_str().unwrap_or("Senior");
            let count = match level {
                "Junior" => 1,
                "Middle" => 2,
                "Senior" => 3,
                _ => return Err("Неизвестный уровень".into()),
            };
            let sets: Vec<Value> =
                serde_json::from_str(include_str!("../ui/profiles.json")).unwrap();
            let q = q.replace('ё', "е");
            let role = sets
                .iter()
                .find(|r| r["name"].as_str().unwrap().to_lowercase().replace('ё', "е") == q)
                .or_else(|| {
                    sets.iter().find(|r| {
                        format!("{} {}", r["name"], r["aliases"])
                            .to_lowercase()
                            .replace('ё', "е")
                            .contains(&q)
                    })
                })
                .ok_or("Профессия не найдена")?;
            let ids = role["ids"].as_array().unwrap();
            let items: Vec<_> = ids
                .iter()
                .take(count)
                .filter_map(|id| apps.iter().find(|a| a["id"] == *id).map(summary))
                .collect();
            Ok(json!({"level":level,"apps":items}))
        }
        "list_installed" => {
            let managed: Vec<_> = library::states()?
                .into_iter()
                .filter_map(|(id, s)| s.current.map(|v| json!({"id":id,"version":v.tag})))
                .collect();
            Ok(
                json!({"managed":managed,"subsystem":crate::subsystem_inventory(),"external":library::external()}),
            )
        }
        _ => {
            let id = param("id")?;
            let a = apps
                .iter()
                .find(|a| a["id"] == id)
                .ok_or("Нет такого приложения")?;
            match name {
                "get_app" => Ok(a.clone()),
                "queue_download" => {
                    if a["windows_x64"].is_null() {
                        return Err("Нет сборки".into());
                    }
                    let dir = library::downloads()?;
                    let key = id.to_owned();
                    tauri::async_runtime::spawn(async move {
                        if let Err(e) = transfer(&key, dir, |_| {}).await {
                            eprintln!("{}: {}", key, e)
                        }
                    });
                    Ok(json!({"requested":id}))
                }
                "download_app" => {
                    Ok(json!({"file":transfer(id,library::downloads()?,|_|{}).await?}))
                }
                "install_app" => Ok(json!(library::operate(id, "agent_install", false).await?)),
                "check_updates" => Ok(json!(library::operate(id, "check", false).await?)),
                _ => Err("Неизвестный инструмент".into()),
            }
        }
    }
}
async fn handle(msg: Value, ready: &mut bool) -> Option<Value> {
    let id = msg.get("id")?;
    let error = |code: i32, message: &str| json!({"jsonrpc":"2.0","id":id,"error":{"code":code,"message":message}});
    if msg["jsonrpc"] != "2.0" {
        return Some(error(-32600, "Invalid request"));
    }
    let params = &msg["params"];
    let result = match msg["method"].as_str()? {
        "initialize" => {
            *ready = true;
            let v = match params["protocolVersion"].as_str() {
                Some(v @ ("2024-11-05" | "2025-03-26" | "2025-06-18")) => v,
                _ => "2025-11-25",
            };
            json!({"protocolVersion":v,"capabilities":{"tools":{}},"serverInfo":{"name":"CheKakCraft","version":env!("CARGO_PKG_VERSION")}})
        }
        "ping" => json!({}),
        _ if !*ready => return Some(error(-32002, "Initialize first")),
        "tools/list" => json!({"tools":tools()}),
        "tools/call" => {
            let Some(name) = params["name"].as_str() else {
                return Some(error(-32602, "Missing tool name"));
            };
            let res = call(name, params.get("arguments").unwrap_or(&json!({}))).await;
            let failed = res.is_err();
            let text = res.map(|v| v.to_string()).unwrap_or_else(|e| e);
            json!({"isError":failed,"content":[{"type":"text","text":text}]})
        }
        _ => return Some(error(-32601, "Method not found")),
    };
    Some(json!({"jsonrpc":"2.0","id":id,"result":result}))
}
pub fn serve() {
    let mut ready = false;
    let mut out = std::io::stdout().lock();
    for line in std::io::stdin().lock().lines().map_while(Result::ok) {
        let response = match serde_json::from_str(&line) {
            Ok(m) => tauri::async_runtime::block_on(handle(m, &mut ready)),
            Err(_) => Some(
                json!({"jsonrpc":"2.0","id":null,"error":{"code":-32700,"message":"Parse error"}}),
            ),
        };
        if let Some(value) = response {
            if writeln!(out, "{value}").and_then(|_| out.flush()).is_err() {
                break;
            }
        }
    }
}
