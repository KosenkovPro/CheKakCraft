fn main() {
    println!("cargo:rerun-if-changed=ui/catalog.json");
    let catalog: serde_json::Value =
        serde_json::from_str(include_str!("ui/catalog.json")).expect("invalid catalog");
    // These are reviewed catalog labels, not a general SPDX classifier.
    let reviewed = [
        "Apache-2.0",
        "GPL-2.0",
        "GPL-3.0",
        "AGPL-3.0",
        "MIT",
        "MIT / MPL-2.0",
        "LGPL-2.1",
        "LGPL-3.0",
        "MPL-2.0",
        "BSD-3-Clause",
        "ImageMagick",
        "MS-PL",
    ];
    for app in catalog["apps"].as_array().expect("missing apps") {
        let label = app["license"].as_str().unwrap_or_default();
        let url = app["licenseUrl"].as_str().unwrap_or_default();
        assert!(
            reviewed.contains(&label) && url.starts_with("https://"),
            "License review required for {}",
            app["name"]
        );
        if let Some(pkg) = app.get("windows_v11") {
            let name = pkg["file"].as_str().expect("Windows package name");
            assert!(!name.contains(['/', ':', '\\']) && !name.contains(".."));
            let hash = pkg["sha256"].as_str().expect("missing package digest");
            assert!(hash.len() == 64 && hash.bytes().all(|c| c.is_ascii_hexdigit()));
            assert!(
                pkg["bytes"].as_u64().unwrap() > 0
                    && pkg["url"].as_str().unwrap().starts_with("https://")
            );
            match pkg["kind"].as_str().unwrap() {
                "wsl" => assert!(matches!(app["id"].as_str(), Some("ardour" | "remmina"))),
                "installer" => assert!(
                    name.ends_with(".exe")
                        || name.ends_with(".msixbundle")
                        || name.ends_with(".msi")
                ),
                "zip" | "7z" | "exe" | "inno" | "nullsoft" | "portable" | "standalone" | "msi"
                | "wix" => {
                    let rel = pkg["entrypoint"].as_str().unwrap();
                    assert!(
                        rel.ends_with(".exe")
                            && !rel.contains([':', '\\'])
                            && rel.split('/').all(|c| !matches!(c, "" | "." | ".."))
                    );
                }
                _ => panic!("Unknown package type for {}", app["name"]),
            }
        }
        if let Some(exe) = app["exe"].as_str() {
            assert!(exe.ends_with(".exe") && !exe.contains(['/', ':', '\\']));
            assert!(
                app["windows_x64"]["file"]
                    .as_str()
                    .unwrap()
                    .ends_with(".zip")
                    || app["windows_x64"]["file"]
                        .as_str()
                        .unwrap()
                        .ends_with(".7z")
            );
            let hash = app["licenseSha256"].as_str().expect("missing license hash");
            assert!(hash.len() == 64 && hash.bytes().all(|c| c.is_ascii_hexdigit()));
        }
        if app["sourceOnly"] == true || app["platform"] == "linux" {
            assert!(
                app["windows_x64"].is_null(),
                "Unexpected Windows package for {}",
                app["name"]
            );
        }
    }
    println!("cargo:rerun-if-changed=ui/locales");
    let codes: serde_json::Value =
        serde_json::from_str(include_str!("ui/locales/languages.json")).unwrap();
    let mut packs = serde_json::Map::new();
    for code in codes.as_object().unwrap().keys() {
        assert!(code.bytes().all(|b| b.is_ascii_alphanumeric() || b == b'-'));
        let mut pack = serde_json::Map::new();
        for group in ["interface", "catalog", "messages"] {
            let path = format!("ui/locales/{code}/{group}.json");
            let values: serde_json::Map<String, serde_json::Value> =
                serde_json::from_slice(&std::fs::read(path).unwrap()).unwrap();
            for (key, value) in values {
                assert!(
                    value
                        .as_str()
                        .is_some_and(|s| !s.trim().is_empty() && !s.contains(['<', '>'])),
                    "{code}/{key}"
                );
                assert!(pack.insert(key, value).is_none());
            }
        }
        packs.insert(code.clone(), serde_json::Value::Object(pack));
    }
    let out = std::path::PathBuf::from(std::env::var_os("OUT_DIR").unwrap()).join("languages.json");
    std::fs::write(out, serde_json::to_vec(&packs).unwrap()).unwrap();
    tauri_build::build()
}
