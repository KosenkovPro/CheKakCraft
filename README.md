[CheKakStore](https://chekak.store/) · **English** · [Русский](README.ru.md)

# CheKakCraft

Our goal is to make professional software accessible to everyone, regardless of what they can afford. CheKakCraft is a desktop launcher designed to help people find, install, and update free and open-source tools for office work, design, photography, video, and audio.

> “Kids want to play too.” — © Xatab
>
> Thank you, Xatab, for our childhood! You gave us more than games. You showed us how to stay human, to share what we know, to help one another without expecting anything in return, and never to profit from someone else’s hardship.
>
> Today we’re carrying your work forward. We’re doing it openly and lawfully, through free software alternatives and clean-room development, guided by the same principle that technology should serve people, not profit. This program is my contribution to keeping that tradition alive.
>
> Rest in peace, legend — Radik Nizamutdinov.

## Desktop 1.2.0

[Download 1.2.0](https://github.com/KosenkovPro/CheKakCraft/releases/tag/v1.2.0) · [1.1.0 verification in Russian](docs/verification-1.1.ru.md) · [Catalog](https://github.com/KosenkovPro/CheKakCraftCatalog) · [Library and MCP guide in Russian](docs/library-mcp.ru.md)

Find alternatives by product name or task. Select a role and experience level to build a toolkit. Choose from 15 interface languages using the globe button. The selection is saved and takes effect immediately, even in an open app card.

![Home in graphite](docs/screenshots/home.png)

| Light theme | Professional toolkits | App details and comparison |
| --- | --- | --- |
| ![Light theme](docs/screenshots/light.png) | ![Designer toolkit](docs/screenshots/professions.png) | ![WordCraft details](docs/screenshots/application.png) |

The signed catalog includes 112 entries. On Windows x64, 106 entries support managed installation. GIMP, Files, PowerToys and VirtualBox use system installers. Ardour and Remmina require WSL 2 with WSLg and run in a dedicated Ubuntu distribution. Linux x64 has 29 direct packages. Both Intel and Apple Silicon Macs have 16 downloads each, including three portable command-line tools. Other entries link to project sites. Package availability does not guarantee compatibility with every OS version.

You can pause or cancel transfers and resume interrupted catalog downloads. Portable apps support launching, version pinning, rollback and opt-in updates while the launcher is open. Windows registry matches are read-only. Running system installers always requires confirmation.

License links refer to application source code. Third-party binaries, trademarks and model weights may have separate terms. The local AI section lists GGUF files from Downloads/CheKakCraft/Models and queries the local Ollama server for available models. The preferred model is saved only in CheKakCraft.

Build with Rust MSVC, Visual Studio C++ Build Tools, and WebView2 using `cargo build --target x86_64-pc-windows-msvc`. The current Tauri frontend uses local HTML, CSS, and JavaScript. The bundled snapshot in `ui/catalog.json` comes from [CheKakCraftCatalog](https://github.com/KosenkovPro/CheKakCraftCatalog).

## Installation

| System | Package |
| --- | --- |
| Windows 10 and 11 x64 | setup.exe or MSI |
| Ubuntu x64 | DEB or AppImage |
| Arch Linux x64 | pkg.tar.zst |
| macOS Intel | x64.dmg |
| macOS Apple Silicon | aarch64.dmg |

Check your download against SHA256SUMS in the release. Run `python scripts/verify_release.py v1.2.0` with Python 3.11+ to download and verify all seven packages. The catalog signature authenticates the catalog only. The installers lack commercial code signing and Apple notarization. Your system may block installation.

## Local MCP server

Point your client to the installed `chekakcraft-mcp` executable, with the `.exe` extension on Windows. The client starts it over stdio without arguments. Try `list_professions`, then `plan_profession` with `{"profession":"designer","level":"Senior"}`. Review the results with `get_app`. Use `queue_download` and keep the client open while monitoring `list_downloads`. The desktop queue can pause or cancel these transfers. All clients share the per-app installation permissions set in the desktop app. The server has no command to launch software or grant permissions.

## Features

- **Search by task or by a familiar name.** Look up a program you already know, a file format, or a task. Compare three tools by task, license and download size.
- **Build a professional toolkit.** Choose a profession and experience level, review the suggested tools, and download the ones you need.
- **Manage a personal library.** Prefer portable builds, track versions, and opt into automatic updates for individual apps.
- **Work offline.** Search the cached catalog, launch installed apps, and reuse downloaded packages.
- **Connect a local AI agent through MCP.** Let it find and download compatible builds. Automatic installation requires prior approval for each app.

The catalog uses GitHub Releases and verified official project sources. Each application has its own license. The [MIT license](LICENSE) covers CheKakCraft.

[Editing official translations](docs/TRANSLATING.md) (Russian)

## Developer and support

Developed by **Kosenkov Ivan**

[CheKakStore](https://chekak.store/) · [support@chekak.store](mailto:support@chekak.store) · [Telegram](https://t.me/chekakstore)

---

Times change, but the idea remains the same. People should have easy access to good tools without unnecessary barriers. We’re bringing that principle to free software by selecting tools, packaging them, and putting ready-to-use solutions in people’s hands.

*Repack by Kosenkov*
