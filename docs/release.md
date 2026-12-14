## CheKakCraft 1.1.0

Find open-source alternatives, build a toolkit for one of 20 professions, and manage portable versions. The signed catalog includes 112 projects. The desktop interface is in Russian.

### Windows installation in 1.1.0

- Choose a library folder for new installs. Existing applications stay in place.
- Install 106 applications into the managed library. Additional extraction tools are downloaded on demand and verified by SHA-256.
- Use the publisher's installer for GIMP, PowerToys, Files and VirtualBox. Windows controls MSIX placement.
- Install Ardour and Remmina in a dedicated Ubuntu environment with WSL 2 and WSLg enabled.

From 1.0.0, check for updates in the launcher and choose “Обновить сейчас”. Complete the setup wizard using your existing installation directory.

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
