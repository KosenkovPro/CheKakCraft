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
    tauri_build::build()
}
