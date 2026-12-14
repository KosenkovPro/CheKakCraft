# Проверка CheKakCraft 1.1.0

[Релиз](https://github.com/KosenkovPro/CheKakCraft/releases/tag/v1.1.0) · [Сборки и тесты](https://github.com/KosenkovPro/CheKakCraft/actions/runs/49352668172) · [Каталог, редакция 6](https://github.com/KosenkovPro/CheKakCraftCatalog/commit/cce1014) · [Проверка 1.0.0](verification.ru.md)

## Обновление лаунчера на Windows 11 x64

1. Установили опубликованную сборку 1.0.0 в отдельную папку Launcher на диске E. Сохранили список файлов библиотеки, версий и контрольных сумм.
2. Запустили 1.0.0 и нажали «Обновить сейчас · v1.1.0». Лаунчер загрузил EXE из GitHub Releases, открыл мастер и завершил работу. SHA-256 файла совпал с опубликованным значением `b0ffbe16f9de2b72eb6783ff3f349c9d6f6bfd8d8bf9b54ef10d6b2cc78fad83`.
3. В мастере выбрали обновление поверх существующей установки в той же папке. После запуска версия исполняемого файла и ответ MCP на initialize показали 1.1.0.
4. Повторно проверили SHA-256 для 108 исполняемых файлов Windows и двух отдельных установщиков. Список версий, путей и контрольных сумм совпал с исходным. Лаунчер показал 110 программ. MCP list_installed вернул 108 записей Windows и две записи WSLg.
5. Нашли SumatraPDF через поиск, нажали «Запустить» и проверили путь к работающему процессу и отклик окна. Команда «Проверить обновления» вернула «Актуально».

Скрипт `python scripts/verify_release.py v1.1.0` скачал семь опубликованных пакетов и сверил размеры, SHA256SUMS и контрольные суммы GitHub. Проверка обновления через мастер проводилась на Windows 11.

## Проверка 112 записей

Для 106 приложений проверили файлы в папках библиотеки. В тесте часть пакетов подготовили заранее и импортировали. Полный цикл установки через механизм 1.1.0 отдельно проверили для WinDirStat, CrystalDiskInfo, WinSCP, FreeRDP и smartmontools. Наличие EXE и совпадение хеша не подтверждают работоспособность каждой функции программы.

GIMP установлен штатным мастером. Для PowerToys выполнена административная распаковка MSI без регистрации системных компонентов. Для Files проверен MSIXBundle. Windows управляет папкой установки такого пакета. Для VirtualBox проверен установщик, существующий экземпляр 7.2.2 и его драйверы сохранены.

Ardour и Remmina установлены через APT в отдельной среде Ubuntu на WSL 2. Проверили версии пакетов, вывод --version и появление обоих окон через WSLg. Во время запуска Ardour предупредил о лимите блокируемой памяти. Запись звука под нагрузкой и удалённые подключения не проверялись.

| Программа | Версия или тег | Что проверено |
| --- | --- | --- |
| [AniCraft](https://github.com/storytold/anicraft) | v0.3.0 | EXE и SHA-256 |
| [AnythingLLM](https://github.com/Mintplex-Labs/anything-llm) | v1.21.0 | EXE и SHA-256 |
| [Ardour](https://github.com/Ardour/ardour) | 1:8.4.0+ds1-2ubuntu8 | Окно WSLg |
| [Audacity](https://github.com/audacity/audacity) | 4.0.2.263060742 | EXE и SHA-256 |
| [Axiom](https://github.com/MattMcManis/Axiom) | v1.9.6.1-alpha | EXE и SHA-256 |
| [Betterbird](https://github.com/Betterbird/thunderbird-patches) | 153.9.0 | EXE и SHA-256 |
| [Blender](https://github.com/blender/blender) | 5.3.1 | EXE и SHA-256 |
| [Brave](https://github.com/brave/brave-browser) | v1.101.63 | EXE и SHA-256 |
| [Bulk Crap Uninstaller](https://github.com/BCUninstaller/Bulk-Crap-Uninstaller) | v6.3 | EXE и SHA-256 |
| [CADCraft](https://github.com/storytold/cadcraft) | v0.21.0 | EXE и SHA-256 |
| [Calibre](https://github.com/kovidgoyal/calibre) | 9.20.0 | EXE и SHA-256 |
| [Chromium](https://github.com/chromium/chromium) | 1771677 | EXE и SHA-256 |
| [ComfyUI](https://github.com/Comfy-Org/ComfyUI) | 1.2.5 | EXE и SHA-256 |
| [Cryptomator](https://github.com/cryptomator/cryptomator) | 1.19.7 | EXE и SHA-256 |
| [CrystalDiskInfo](https://github.com/hiyohiyo/CrystalDiskInfo) | 9.9.5 | EXE и SHA-256 |
| [CrystalDiskMark](https://github.com/hiyohiyo/CrystalDiskMark) | 9.0.3 | EXE и SHA-256 |
| [darktable](https://github.com/darktable-org/darktable) | 5.6.2 | EXE и SHA-256 |
| [DBeaver Community](https://github.com/dbeaver/dbeaver) | 26.3.0 | EXE и SHA-256 |
| [DeckCraft](https://github.com/storytold/deckcraft) | v0.20.0 | EXE и SHA-256 |
| [DesignCraft](https://github.com/storytold/designcraft) | v0.22.0 | EXE и SHA-256 |
| [Double Commander](https://github.com/doublecmd/doublecmd) | v1.2.12 | EXE и SHA-256 |
| [EffectCraft](https://github.com/storytold/effectcraft) | v0.26.0 | EXE и SHA-256 |
| [Far Manager](https://github.com/FarGroup/FarManager) | 3.0.6699 | EXE и SHA-256 |
| [FFmpeg](https://github.com/FFmpeg/FFmpeg) | 9.1 | EXE и SHA-256 |
| [FFmpeg Batch AV Converter](https://github.com/eibols/ffmpeg_batch) | 3.2.9 | EXE и SHA-256 |
| [FigCraft](https://github.com/storytold/figcraft) | v0.20.0 | EXE и SHA-256 |
| [Files](https://github.com/files-community/Files) | 4.4.0 | Только MSIXBundle |
| [FilmCraft](https://github.com/storytold/filmcraft) | v0.21.1 | EXE и SHA-256 |
| [Firefox](https://github.com/mozilla-firefox/firefox) | 162.0 | EXE и SHA-256 |
| [Flameshot](https://github.com/flameshot-org/flameshot) | v15.0.0 | EXE и SHA-256 |
| [FreeCAD](https://github.com/FreeCAD/FreeCAD) | 26.3 | EXE и SHA-256 |
| [FreeRDP](https://github.com/FreeRDP/FreeRDP) | 2151 | EXE и SHA-256 |
| [GDevelop](https://github.com/4ian/GDevelop) | 5.6.289 | EXE и SHA-256 |
| [GIMP](https://github.com/GNOME/gimp) | 3.2.8.0 | Установка и EXE |
| [Git for Windows](https://github.com/git-for-windows/git) | v2.56.1.windows.2 | EXE и SHA-256 |
| [GnuPG](https://github.com/gpg/gnupg) | 2.5.24 | EXE и SHA-256 |
| [Godot](https://github.com/godotengine/godot) | 4.8-stable | EXE и SHA-256 |
| [GridCraft](https://github.com/storytold/gridcraft) | v0.20.0 | EXE и SHA-256 |
| [HandBrake](https://github.com/HandBrake/HandBrake) | 1.11.2 | EXE и SHA-256 |
| [HeidiSQL](https://github.com/HeidiSQL/HeidiSQL) | v12.23 | EXE и SHA-256 |
| [ImageGlass Classic](https://github.com/d2phap/ImageGlass) | 10.0.6.906 | EXE и SHA-256 |
| [ImageMagick](https://github.com/ImageMagick/ImageMagick) | 7.1.2.37 | EXE и SHA-256 |
| [Inkscape](https://github.com/inkscape/inkscape) | 1.4.4 | EXE и SHA-256 |
| [Joplin](https://github.com/laurent22/joplin) | v3.7.24 | EXE и SHA-256 |
| [Kdenlive](https://github.com/KDE/kdenlive) | 26.08.3 | EXE и SHA-256 |
| [KeePassXC](https://github.com/keepassxreboot/keepassxc) | 2.8.0 | EXE и SHA-256 |
| [KiCad](https://github.com/KiCad/kicad-source-mirror) | 10.0.8 | EXE и SHA-256 |
| [Kleopatra](https://github.com/KDE/kleopatra) | 5.1.2 | EXE и SHA-256 |
| [Krita](https://github.com/KDE/krita) | 5.3.5.0 | EXE и SHA-256 |
| [Letos](https://github.com/pawelsalawa/letos) | 4.0.4 | EXE и SHA-256 |
| [Libre Hardware Monitor](https://github.com/LibreHardwareMonitor/LibreHardwareMonitor) | v0.9.6 | EXE и SHA-256 |
| [LibreOffice](https://github.com/LibreOffice/core) | 26.8.3.1 | EXE и SHA-256 |
| [LibreWolf](https://github.com/librewolf-community) | 162.0-1 | EXE и SHA-256 |
| [LightCraft](https://github.com/storytold/lightcraft) | v0.23.0 | EXE и SHA-256 |
| [llama.cpp](https://github.com/ggml-org/llama.cpp) | b13171 | EXE и SHA-256 |
| [LMMS](https://github.com/LMMS/lmms) | 1.2.2 | EXE и SHA-256 |
| [Logseq](https://github.com/logseq/logseq) | 2.0.4 | EXE и SHA-256 |
| [LosslessCut](https://github.com/mifi/lossless-cut) | v3.70.2 | EXE и SHA-256 |
| [MaterialCraft](https://github.com/storytold/materialcraft) | v0.5.0 | EXE и SHA-256 |
| [Mixxx](https://github.com/mixxxdj/mixxx) | 2.5.6 | EXE и SHA-256 |
| [MPC-BE](https://github.com/Aleksoid1978/MPC-BE) | 1.9.3 | EXE и SHA-256 |
| [mpv](https://github.com/mpv-player/mpv) | v0.42.0 | EXE и SHA-256 |
| [MyXterm](https://github.com/adramelech/MyXterm) | v0.1.2 | EXE и SHA-256 |
| [Neovim](https://github.com/neovim/neovim) | v0.13.0 | EXE и SHA-256 |
| [Nextcloud Desktop](https://github.com/nextcloud/desktop) | 35.0.5 | EXE и SHA-256 |
| [nomacs](https://github.com/nomacs/nomacs) | 3.22.5 | EXE и SHA-256 |
| [Notepad++](https://github.com/notepad-plus-plus/notepad-plus-plus) | v8.9.9.1 | EXE и SHA-256 |
| [OBS Studio](https://github.com/obsproject/obs-studio) | 33.0.3 | EXE и SHA-256 |
| [Okular](https://github.com/KDE/okular) | 26.12.8376 | EXE и SHA-256 |
| [Ollama](https://github.com/ollama/ollama) | v0.40.22 | EXE и SHA-256 |
| [ONLYOFFICE Desktop Editors](https://github.com/ONLYOFFICE/DesktopEditors) | 10.0.0 | EXE и SHA-256 |
| [OpenSCAD](https://github.com/openscad/openscad) | 2021.01 | EXE и SHA-256 |
| [OrcaSlicer](https://github.com/OrcaSlicer/OrcaSlicer) | v2.5.3 | EXE и SHA-256 |
| [Pandoc](https://github.com/jgm/pandoc) | 3.14 | EXE и SHA-256 |
| [PdfCraft](https://github.com/storytold/pdfcraft) | v0.23.2 | EXE и SHA-256 |
| [PeaZip](https://github.com/peazip/PeaZip) | 11.5.0 | EXE и SHA-256 |
| [PhotoCraft](https://github.com/storytold/photocraft) | v0.24.6 | EXE и SHA-256 |
| [PowerToys](https://github.com/microsoft/PowerToys) | 0.102.3290 | Распаковка MSI и EXE |
| [PrusaSlicer](https://github.com/prusa3d/PrusaSlicer) | version_2.9.8 | EXE и SHA-256 |
| [qBittorrent](https://github.com/qbittorrent/qBittorrent) | 5.3.1 | EXE и SHA-256 |
| [QEMU](https://github.com/qemu/qemu) | 11.1.0 | EXE и SHA-256 |
| [RawTherapee](https://github.com/RawTherapee/RawTherapee) | 5.13 | EXE и SHA-256 |
| [rclone](https://github.com/rclone/rclone) | v1.76.1 | EXE и SHA-256 |
| [Remmina](https://github.com/FreeRDP/Remmina) | 1.4.43+dfsg-0ubuntu0.24.04.2 | Окно WSLg |
| [Rufus](https://github.com/pbatard/rufus) | 4.16 | EXE и SHA-256 |
| [RustDesk](https://github.com/rustdesk/rustdesk) | 1.5.5 | EXE и SHA-256 |
| [ScreenToGif](https://github.com/NickeManarin/ScreenToGif) | 2.43.2 | EXE и SHA-256 |
| [ShareX](https://github.com/ShareX/ShareX) | v22.5.0 | EXE и SHA-256 |
| [Shotcut](https://github.com/mltframework/shotcut) | v26.11.15 | EXE и SHA-256 |
| [Shutter Encoder](https://github.com/paulpacifico/shutter-encoder) | 20.6 | EXE и SHA-256 |
| [smartmontools](https://github.com/smartmontools/smartmontools) | 7.5 | EXE и SHA-256 |
| [SoundCraft](https://github.com/storytold/soundcraft) | v0.21.0 | EXE и SHA-256 |
| [SumatraPDF](https://github.com/sumatrapdfreader/sumatrapdf) | 3.6.1 | Запуск и проверка обновлений |
| [Syncthing](https://github.com/syncthing/syncthing) | v2.2.0 | EXE и SHA-256 |
| [Tabby](https://github.com/Eugeny/tabby) | v1.0.238 | EXE и SHA-256 |
| [Telegram Desktop](https://github.com/telegramdesktop/tdesktop) | 7.5.3 | EXE и SHA-256 |
| [Termora](https://github.com/TermoraDev/termora) | 1.0.17 | EXE и SHA-256 |
| [TextureCraft](https://github.com/storytold/texturecraft) | v0.7.3 | EXE и SHA-256 |
| [Throne](https://github.com/throneproj/Throne) | 1.4.6 | EXE и SHA-256 |
| [Thunderbird](https://github.com/thunderbird/thunderbird-desktop) | 162.0 | EXE и SHA-256 |
| [Tor Browser](https://github.com/torproject/torbrowser-launcher) | 16.0.3 | EXE и SHA-256 |
| [Transmission](https://github.com/transmission/transmission) | 4.1.4 | EXE и SHA-256 |
| [UltiMaker Cura](https://github.com/Ultimaker/Cura) | 5.14.1 | EXE и SHA-256 |
| [VectorCraft](https://github.com/storytold/vectorcraft) | v0.25.3 | EXE и SHA-256 |
| [Ventoy](https://github.com/ventoy/Ventoy) | v1.1.19 | EXE и SHA-256 |
| [VirtualBox Base](https://github.com/VirtualBox/virtualbox) | 7.2.22 | Только установщик |
| [VLC](https://github.com/videolan/vlc) | 3.0.24 | EXE и SHA-256 |
| [VSCodium](https://github.com/VSCodium/vscodium) | 1.143.17232 | EXE и SHA-256 |
| [WinDirStat](https://github.com/windirstat/windirstat) | 2.9.3 | EXE и SHA-256 |
| [WinSCP](https://github.com/winscp/winscp) | 6.7.2 | EXE и SHA-256 |
| [WordCraft](https://github.com/storytold/wordcraft) | v0.21.0 | EXE и SHA-256 |
| [Zettlr](https://github.com/Zettlr/Zettlr) | 4.11.1 | EXE и SHA-256 |
