# Tiya Download Manager (TDM) — Branding Implementation Report

**Date:** 2026-11-29  
**Upstream Reference:** [anefzaoui/misterdownloadmanager](https://github.com/anefzaoui/misterdownloadmanager) (v`0.5.2`, `GPL-3.0-or-later`)  
**Target Workspace:** `d:\Project-Code\TDM`

---

## 1. Executive Summary

Tiya Download Manager (**TDM**) has been implemented on top of the existing Rust workspace architecture while preserving all download engines, torrent/video/debrid pipelines, internal crate package names (`mdm-*`), and browser integration protocol identifiers (`HOST_NAME`, extension IDs, and IPC schemas).

| Property | Value |
|---|---|
| **Application Name** | `Tiya Download Manager` |
| **Short Name** | `TDM` |
| **Main Executable** | `TiyaDownloadManager.exe` |
| **Companion Executables** | `TiyaDownloadManager-cli.exe`, `TiyaDownloadManager-nmhost.exe`, `TiyaDownloadManager-mcp.exe` |
| **Windows App ID (`AppUserModelID`)** | `com.tiya.downloadmanager` |
| **Default Data Directory** | `%APPDATA%\tiyadownloadmanager` (with `TDM_DATA_DIR` / `MDM_DATA_DIR` override & non-destructive `downloads.json` migration) |
| **Default Visual Theme** | `tiya` (Dark Navy `#0b1324` / `#101b33` + Electric Blue `#2589ff` / `#38bdf8` / `#1868e0`, rounded radius `6`, gradient progress bars, smooth ClearType typography) |
| **License** | `GPL-3.0-or-later` (all upstream copyright and attribution notices preserved) |

---

## 2. Branding Changes by Category

### 2.1 Application Icons, Extension Icons & Build Script
- **Original App Artwork:** [art/Tiya Download Manager.png](file:///d:/Project-Code/TDM/art/Tiya%20Download%20Manager.png)
- **Bundled Windows App Icons:** `crates/app/assets/icons/app/tdm-{16,20,24,32,48,64,128,256}.png` and multi-resolution [tdm.ico](file:///d:/Project-Code/TDM/crates/app/assets/icons/app/tdm.ico)
- **Browser Extension Icons:** `extension/icons/icon-{16,32,48,128}.png` plus refreshed inline `LOGO` data URI in [extension/video.js](file:///d:/Project-Code/TDM/extension/video.js)
- **Build & Packaging Scripts:**
  - [tools/icon/build_icon.py](file:///d:/Project-Code/TDM/tools/icon/build_icon.py) updated to target `tdm-*.png`, `tdm.ico`, and extension icon outputs from `art/Tiya Download Manager.png`.
  - [crates/app/build.rs](file:///d:/Project-Code/TDM/crates/app/build.rs) embeds `tdm.ico` and sets Windows PE `VERSIONINFO` (`ProductName`, `FileDescription` = `Tiya Download Manager`, `LegalCopyright` preserving Ahmed Nefzaoui & `GPL-3.0-or-later`).

### 2.2 Visual Theme, Toolbar Icons & Splash Screen
- **Theme Definition:** [crates/app/assets/themes/tiya.toml](file:///d:/Project-Code/TDM/crates/app/assets/themes/tiya.toml)
- **Original Toolbar & Status Icons:** Dual-tone SVG icon set under `crates/app/assets/themes/tiya/icons/` (`tb-*`, `st-*`, `ui-*-symbolic.svg`) and pure-white `ui-to-tray-symbolic.png` sizes (`16, 24, 32, 48`).
- **Registration & Palette:**
  - [crates/app/src/themeicons.rs](file:///d:/Project-Code/TDM/crates/app/src/themeicons.rs): registered `"tiya"` in `SETS` and added coverage to `themeicons::tests`.
  - [crates/app/src/palette.rs](file:///d:/Project-Code/TDM/crates/app/src/palette.rs): added `&TIYA` to `builtins()` (`[&'static Theme; 10]`) and theme test coverage.
  - [crates/app/src/settings.rs](file:///d:/Project-Code/TDM/crates/app/src/settings.rs): set default `theme: "tiya"`, `always_dark: true`, `smooth_text: true`.
  - [crates/app/src/winui.rs](file:///d:/Project-Code/TDM/crates/app/src/winui.rs): modern rounded gradient `progress_bar` & `meter_in` rendering when `ProgressLook::Bar` is active with rounded corners, and updated embedded 48px/32px TDM icons.
- **Startup Splash Screen:**
  - [crates/app/src/splash.rs](file:///d:/Project-Code/TDM/crates/app/src/splash.rs): frameless dark-navy & electric-blue splash viewport with `tdm-128.png`, `TDM` badge, rounded electric-blue progress bar, click/Esc dismissal, auto-close timer, and `/show splash` preview support wired in [crates/app/src/app.rs](file:///d:/Project-Code/TDM/crates/app/src/app.rs).

### 2.3 Executables, Window Titles, About Dialog & App ID
- **Binaries (`[[bin]]` targets):**
  - [crates/app/Cargo.toml](file:///d:/Project-Code/TDM/crates/app/Cargo.toml) -> `TiyaDownloadManager`
  - [crates/cli/Cargo.toml](file:///d:/Project-Code/TDM/crates/cli/Cargo.toml) -> `TiyaDownloadManager-cli`
  - [crates/nmhost/Cargo.toml](file:///d:/Project-Code/TDM/crates/nmhost/Cargo.toml) -> `TiyaDownloadManager-nmhost`
  - [crates/mcp/Cargo.toml](file:///d:/Project-Code/TDM/crates/mcp/Cargo.toml) -> `TiyaDownloadManager-mcp`
- **Windows App ID & Titles:**
  - [crates/app/src/lib.rs](file:///d:/Project-Code/TDM/crates/app/src/lib.rs): `APP_ID = "com.tiya.downloadmanager"`, `MAIN_TITLE = concat!("Tiya Download Manager ", env!("CARGO_PKG_VERSION"))`, invokes `win32::set_app_user_model_id(APP_ID)` on startup.
  - [crates/app/src/win32.rs](file:///d:/Project-Code/TDM/crates/app/src/win32.rs): added `set_app_user_model_id`, updated `REGISTERED_NAME = "Tiya Download Manager"`, `CAPABILITIES = r"Software\TiyaDownloadManager\Capabilities"`, `TORRENT_PROGID = "TiyaDownloadManager.Torrent"`, `MAGNET_PROGID = "TiyaDownloadManager.Magnet"`, `InstallLanguage`/`InstallTorrents` registry subkey `Software\TiyaDownloadManager`, running mutex `TiyaDownloadManager.Running`, Run value `"TiyaDownloadManager"`, and `TiyaDownloadManager-nmhost.exe` lookup (with legacy fallback).
  - [crates/app/src/help.rs](file:///d:/Project-Code/TDM/crates/app/src/help.rs): updated About window title to `"About Tiya Download Manager"` and body copy crediting Mister Download Manager by Ahmed Nefzaoui under GPL-3.0-or-later.
  - [crates/app/src/app.rs](file:///d:/Project-Code/TDM/crates/app/src/app.rs), [tray/picture.rs](file:///d:/Project-Code/TDM/crates/app/src/tray/picture.rs), [phone.rs](file:///d:/Project-Code/TDM/crates/app/src/phone.rs), [droptarget.rs](file:///d:/Project-Code/TDM/crates/app/src/droptarget.rs), [chrome.rs](file:///d:/Project-Code/TDM/crates/app/src/chrome.rs), [crashui.rs](file:///d:/Project-Code/TDM/crates/app/src/crashui.rs), [secrets.rs](file:///d:/Project-Code/TDM/crates/app/src/secrets.rs), [diskwatch.rs](file:///d:/Project-Code/TDM/crates/app/src/diskwatch.rs), [langpick.rs](file:///d:/Project-Code/TDM/crates/app/src/langpick.rs): updated window titles, tray menu labels, secret service name, drop target title, and `tdm-*` icon assets.
  - [crates/remote/web/manifest.webmanifest](file:///d:/Project-Code/TDM/crates/remote/web/manifest.webmanifest) & [crates/remote/src/tls.rs](file:///d:/Project-Code/TDM/crates/remote/src/tls.rs): updated PWA manifest name/short_name/colors and self-signed TLS CN.

### 2.4 Data Directory & Backward Compatibility
- [crates/ipc/src/lib.rs](file:///d:/Project-Code/TDM/crates/ipc/src/lib.rs): `data_dir()` resolves `base.join("tiyadownloadmanager")` by default, checks `TDM_DATA_DIR` before falling back to `MDM_DATA_DIR`, and non-destructively copies `downloads.json` from `%APPDATA%\misterdownloadmanager` or `idmnext` when `tiyadownloadmanager` does not exist yet.
- Launchers in [crates/cli/src/main.rs](file:///d:/Project-Code/TDM/crates/cli/src/main.rs), [crates/nmhost/src/main.rs](file:///d:/Project-Code/TDM/crates/nmhost/src/main.rs), [crates/mcp/src/main.rs](file:///d:/Project-Code/TDM/crates/mcp/src/main.rs), and [crates/app/src/extension.rs](file:///d:/Project-Code/TDM/crates/app/src/extension.rs) look for `TiyaDownloadManager*.exe` first with legacy executable fallbacks.

### 2.5 Browser Integration Display Names (Protocol IDs Preserved)
- **Preserved unchanged** in `crates/ipc/src/extension.rs`, `crates/ipc/src/browsers.rs`, and extension manifests:
  - `HOST_NAME = "com.misterdownloadmanager.host"`
  - `UNPACKED_ID`, `STORE_ID`, `FIREFOX_ID = "integration@misterdownloadmanager.com"`
  - Extension manifest `"key"` and browser extension packaging structure.
- **Updated user-facing strings:**
  - All **52** locale files under `extension/_locales/*/messages.json` updated cleanly in JSON `"message"` values (`Tiya Download Manager` / `TDM`), preserving keys and `$...$` placeholders and validated with `ConvertFrom-Json`.
  - [extension/video.js](file:///d:/Project-Code/TDM/extension/video.js): updated `FALLBACK` strings and embedded `LOGO` base64.
  - [crates/nmhost/src/main.rs](file:///d:/Project-Code/TDM/crates/nmhost/src/main.rs): native messaging manifest `"description": "Tiya Download Manager"` and user-facing error messages.
  - [crates/app/src/extension.rs](file:///d:/Project-Code/TDM/crates/app/src/extension.rs): updated `"Add Tiya Download Manager to your browser"` dialog title, status strings, and `the_refusal_says_what_to_do` test.

### 2.6 Windows Installer, Shortcuts, Start Menu & Self-Updater
- [tools/installer/mdm.iss](file:///d:/Project-Code/TDM/tools/installer/mdm.iss):
  - New unique Inno Setup `AppId={{B5C9A3A3-CE41-4799-8A97-52AE45E794FF}}`
  - `AppName = "Tiya Download Manager"`, `AppExe = "TiyaDownloadManager.exe"`, `HostExe = "TiyaDownloadManager-nmhost.exe"`, plus `TiyaDownloadManager-cli.exe` and `TiyaDownloadManager-mcp.exe`
  - `SetupIconFile = tdm.ico`, `OutputBaseFilename = TiyaDownloadManager-{#AppVersion}-setup` (and `-{#Arch}`)
  - `[Icons]` Start Menu (`{autoprograms}\{#AppName}`) and optional Desktop (`{autodesktop}\{#AppName}`) shortcuts tagged with `AppUserModelID: "com.tiya.downloadmanager"`
  - `[Registry]` & `[Code]`: `Software\TiyaDownloadManager`, `TiyaDownloadManager.Torrent`, `TiyaDownloadManager.Magnet`, `RunningMutex = 'TiyaDownloadManager.Running'`, `{userappdata}\tiyadownloadmanager`, while keeping `[UninstallDelete]` `com.misterdownloadmanager.host*.json` and bundling `LICENSE.txt` & `ATTRIBUTION.txt`
- [tools/installer/languages.py](file:///d:/Project-Code/TDM/tools/installer/languages.py) & 86 `tools/installer/languages/*.isl` files updated for `Tiya Download Manager`.
- [tools/installer/build.ps1](file:///d:/Project-Code/TDM/tools/installer/build.ps1): updated Windows binary copies, portable `data\README.txt`, zip names (`TiyaDownloadManager-$version-portable$suffix.zip`, `TiyaDownloadManager-$version-$Arch.zip`), and `SHA256SUMS.txt` selection.
- [crates/tools/src/update.rs](file:///d:/Project-Code/TDM/crates/tools/src/update.rs) & [crates/app/src/update.rs](file:///d:/Project-Code/TDM/crates/app/src/update.rs): updated Windows release asset names (`TiyaDownloadManager-{version}-{tail}{ext}`) and corresponding unit tests.

### 2.7 Documentation, Attribution & Metadata
- [Cargo.toml](file:///d:/Project-Code/TDM/Cargo.toml): preserved `license = "GPL-3.0-or-later"`, updated `authors` to `["Tiya Download Manager Contributors", "Ahmed Nefzaoui"]`.
- [ATTRIBUTION.md](file:///d:/Project-Code/TDM/ATTRIBUTION.md): documented TDM derivative status and original assets at top while keeping all upstream third-party and librqbit contributor tables intact.
- Updated user-facing docs: [README.md](file:///d:/Project-Code/TDM/README.md), [docs/README.md](file:///d:/Project-Code/TDM/docs/README.md), [docs/getting-started.md](file:///d:/Project-Code/TDM/docs/getting-started.md), [docs/command-line.md](file:///d:/Project-Code/TDM/docs/command-line.md), [docs/portable.md](file:///d:/Project-Code/TDM/docs/portable.md), [docs/themes.md](file:///d:/Project-Code/TDM/docs/themes.md), [docs/browser-integration.md](file:///d:/Project-Code/TDM/docs/browser-integration.md), and [docs/ai-assistants.md](file:///d:/Project-Code/TDM/docs/ai-assistants.md).
- Updated Windows integration tests: [crates/mcp/tests/stdio.rs](file:///d:/Project-Code/TDM/crates/mcp/tests/stdio.rs), `crates/app/tests/*.rs`, [crates/cli/tests/launcher.rs](file:///d:/Project-Code/TDM/crates/cli/tests/launcher.rs), [crates/nmhost/tests/host.rs](file:///d:/Project-Code/TDM/crates/nmhost/tests/host.rs).

---

## 3. Build & Verification Results

All builds and tests were executed with `--no-default-features` (MSVC host without optional `NASM`/`libclang` toolchain components).

### 3.1 Built Binaries & CLI Metadata (`cargo build --workspace --no-default-features`)
All workspace crates and Windows binaries compiled cleanly after the final edit:
- `target\debug\TiyaDownloadManager.exe`
- `target\debug\TiyaDownloadManager-cli.exe` (`TiyaDownloadManager-cli 0.5.2`)
- `target\debug\TiyaDownloadManager-nmhost.exe`
- `target\debug\TiyaDownloadManager-mcp.exe` (`TiyaDownloadManager-mcp 0.5.2`)

### 3.2 Post-Final-Edit Test Results
Executed after the final source edit (`crates/cli/src/lib.rs`):
- `cargo test -p tdm-app --no-default-features --lib`: **1008 passed, 0 failed**, 5 ignored
- `cargo test -p tdm-cli -p tdm-mcp -p tdm-nmhost --no-default-features`:
  - `tdm-cli`: **24** lib unit tests passed + `tests/launcher.rs` passed (`0 failed`)
  - `tdm-mcp`: **3** lib unit tests passed + **2** `tests/stdio.rs` tests passed (`0 failed`)
  - `tdm-nmhost`: **37** unit tests passed + **6** `tests/host.rs` tests passed (`0 failed`)
- `cargo test -p tdm-app --no-default-features --test cli_crash --test cli_json --test cli_proxy`:
  - `cli_crash`: **1 passed, 0 failed**
  - `cli_json`: **2 passed, 0 failed**
  - `cli_proxy`: **4 passed, 0 failed**

Prior full-workspace `--lib` run before adding `name = "TiyaDownloadManager-cli"` in `crates/cli/src/lib.rs` (`cargo test --workspace --no-default-features --lib`):
- `tdm-tools`: **297 passed, 0 failed**, 7 ignored (including `update::tests::the_windows_names_are_build_ps1_s`)
- `tdm-engine`: **265 passed, 0 failed**, 1 ignored
- `tdm-torrent`: **114 passed, 0 failed**
- `tdm-ipc`: **80 passed, 0 failed**
- `tdm-extract`: **48 passed, 0 failed**
- `tdm-crash`: **38 passed, 0 failed**
- `tdm-labserver`: **32 passed, 0 failed**
- `tdm-debrid`: **20 passed, 0 failed**
- `tdm-cnl`: **11 passed, 0 failed**
- `tdm-remote`: **11 passed, 0 failed**
- `tdm-geo`: **4 passed, 0 failed**
- `tdm-android` & `tdm-filedialog`: **0 passed, 0 failed**

### 3.4 Known Host Tooling / Scope Notes
- Inno Setup (`ISCC.exe`) is not installed on this machine, so `tools/installer/mdm.iss` was validated via inspection and the Rust cross-check assertions (`win32::startup_tests::the_installer_writes_the_same_entry`, `tdm_tools::update::tests::the_windows_names_are_build_ps1_s`), rather than executing `ISCC.exe`.
- Optional `video-ffmpeg` / `self-test` features requiring `NASM` / `libclang` were excluded (`--no-default-features`), and GUI-window `#[ignore]` integration tests (`close_without_tray`, `startup_tray`) were compile-checked (`--no-run`) rather than launched interactively.
