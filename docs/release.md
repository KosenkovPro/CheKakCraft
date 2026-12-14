## CheKakCraft 1.1.1

- Installed apps now show their launch buttons on the first render. If the destination setting is missing, the launcher can recover a unique Apps location from installed records.
- The launcher and MCP can share an explicit portable profile next to their executables.
- Completed, failed and cancelled downloads stay in history. The footer counts only active and queued transfers. Paused downloads have their own counter.

From 1.1.0, check for updates and select “Обновить сейчас”. Keep the existing installation directory. See the [library guide](https://github.com/KosenkovPro/CheKakCraft/blob/main/docs/library-mcp.ru.md) for portable profiles.

| Platform | Download |
| --- | --- |
| Windows 10 and 11 x64 | setup.exe for the current user or MSI |
| Ubuntu x64 | DEB or AppImage |
| Arch Linux x64 | pkg.tar.zst |
| macOS Intel | x64.dmg |
| macOS Apple Silicon | aarch64.dmg |

Compare your download against SHA256SUMS. The catalog signature authenticates the catalog only. The installers have no commercial code-signing certificate or Apple notarization. Operating systems may block installation. No administrator access is required for portable installation in a writable folder.

Automatic updates are opt-in per portable app. Close the app before updating. Keep a backup of settings stored inside a portable directory. System packages use their own installation wizard. macOS disk images and Linux package updates require manual completion.

[Руководство на русском](https://github.com/KosenkovPro/CheKakCraft/blob/main/README.ru.md) · [MCP](https://github.com/KosenkovPro/CheKakCraft/blob/main/docs/library-mcp.ru.md) · [Support](mailto:support@chekak.store)
