# Tiya Download Manager (TDM) — Project Audit

**Upstream Base:** `https://github.com/anefzaoui/misterdownloadmanager` (`main` branch, commit `d3f247eb`, version `0.5.2`)  
**Target Brand:** Tiya Download Manager (TDM)  
**License:** `GPL-3.0-or-later` (`LICENSE`)  
**Workspace Root:** `d:\Project-Code\TDM`  
**Audit Status:** Read-only repository audit (no source code modified)

---

## 1. Executive Summary

Mister Download Manager (MDM) is a mature, clean-room Rust desktop download manager (`edition = "2024"`, MSRV `1.98`) modeled on the classic Internet Download Manager (IDM) workflow while adding built-in BitTorrent/magnet support, hybrid `yt-dlp`/`ffmpeg` video downloading, `gallery-dl` integration, Click'n'Load v2, debrid unlocking, a local HTTPS remote-control web UI, an MCP server for AI assistants, offline IP-to-country geolocation, and 87 UI languages.

The codebase is cleanly modularized into **17 workspace crates** under `crates/` plus a standalone **9-target fuzzing workspace** (`fuzz/`), a cross-browser **Manifest V3 extension** (`extension/`), **Inno Setup 6** Windows packaging (`tools/installer/`), and extensive Python/Node/PowerShell automation (`tools/`). Windows is the primary desktop target (`crates/app/src/win32.rs` contains ~11,100+ lines of focused Win32/COM/DirectWrite/DWM/OLE/Registry/IAT integration), while the rest of the workspace enforces `#![deny(unsafe_code)]` via `[workspace.lints.rust]`.

Transforming MDM into **Tiya Download Manager (TDM)** is completely feasible without rewriting engines or breaking architecture, provided that:
1. All internal crates (`mdm-*`), working engines (`tdm-engine`, `tdm-torrent`, `tdm-tools`, `tdm-extract`, `tdm-debrid`, `tdm-cnl`, `tdm-geo`), and protocol contracts remain intact.
2. Windows build prerequisites (`NASM`, `LLVM/libclang`, `CMake`, `Inno Setup 6.3+`, `Python 3`, `Node.js 22`) are provisioned on the build host.
3. All external branding, registry namespaces, native messaging host IDs, extension IDs, updater endpoints, and GPL-3.0 / third-party attributions are updated coherently.

---

## 2. Workspace Inventory

### 2.1 Workspace Crates (`Cargo.toml`)

All 17 member crates share `version = "0.5.2"`, `edition = "2024"`, `rust-version = "1.98"`, `license = "GPL-3.0-or-later"`, `authors = ["Ahmed Nefzaoui"]`, and `unsafe_code = "deny"` (except `crates/app/src/win32.rs`, which explicitly opts in for Windows FFI).

| Crate | Path | Targets | Role |
|---|---|---|---|
| `tdm-app` | `crates/app` | `lib:tdm_app`, `bin:misterdownloadmanager`, 14 integration tests | Main egui desktop GUI (`#![windows_subsystem = "windows"]`), `--headless` daemon mode, `--cli` host execution, crash monitor UI |
| `tdm-engine` | `crates/engine` | `lib:tdm_engine`, `example:slow_disk`, 21 integration tests | Segmented HTTP(S)/FTP(S) download engine, planner, resume/repair, anti-bot `browserlike` (`wreq`), site extractors, folder crawler, hub resolver, remote ZIP reader |
| `tdm-cli` | `crates/cli` | `lib:tdm_cli`, `bin:misterdownloadmanager-cli`, `test:launcher` | Headless CLI (`get`, `resume`, video, torrent, automation API commands); thin launcher forwarding to `misterdownloadmanager --cli` |
| `tdm-nmhost` | `crates/nmhost` | `bin:misterdownloadmanager-nmhost`, `test:host` | Browser native messaging host (`com.misterdownloadmanager.host`), Windows/Unix manifest registrar (`--register`/`--unregister`/`--repair`) |
| `tdm-ipc` | `crates/ipc` | `lib:tdm_ipc` | Single-instance `instance.lock` + `127.0.0.1` `ipc.json` protocol, CLI switch parser, capture rules, site rules, extension IDs & browser manifest paths |
| `tdm-remote` | `crates/remote` | `lib:tdm_remote`, `test:server` | Local HTTPS remote-control server (port `8463`), device pairing, self-signed TLS cert, embedded PWA/web assets (`crates/remote/web/`) |
| `tdm-mcp` | `crates/mcp` | `lib:tdm_mcp`, `bin:misterdownloadmanager-mcp`, `test:stdio` | Stdio MCP server (`rmcp`) exposing download control to AI assistants |
| `tdm-crash` | `crates/crash` | `lib:tdm_crash`, `bin:mdm-symbolicate`, `example:crashy`, 2 tests | Out-of-process crash/freeze monitor, Breakpad minidumps, symbolication, GitHub crash report formatting |
| `tdm-tools` | `crates/tools` | `lib:tdm_tools`, 8 integration tests | `yt-dlp`, `ffmpeg`, `gallery-dl`, `node`/`deno`/`qjs`, and Mesa `llvmpipe` manager; HLS/DASH hybrid downloader; OpenPGP release & app self-updater |
| `tdm-torrent` | `crates/torrent` | `lib:tdm_torrent`, 4 examples | BitTorrent & magnet session over patched `librqbit 9.1.0`, partial-file `.parts` storage, blocklists, public trackers, `.torrent` watch folder |
| `tdm-debrid` | `crates/debrid` | `lib:tdm_debrid`, 5 integration tests | File-host unlocker & remote cloud-torrent support for Real-Debrid, AllDebrid, Premiumize, TorBox, Mega-Debrid |
| `tdm-extract` | `crates/extract` | `lib:tdm_extract` | In-process ZIP/TAR/GZ/XZ extraction + repair damage locator; external 7-Zip (`7z.exe`) for 7z/RAR; optional HatchZip |
| `tdm-cnl` | `crates/cnl` | `lib:tdm_cnl` | Click'n'Load v2 local HTTP server (`127.0.0.1:9666`) with `rquickjs` key evaluation and AES-128-CBC decryption |
| `tdm-geo` | `crates/geo` | `lib:tdm_geo`, `example:flag_atlas` | Embedded offline DB-IP IPv4/IPv6 country table (`ipcountry.bin.xz`) + 250-flag sprite atlas (`flags.png`) |
| `tdm-filedialog` | `crates/filedialog` | `lib:tdm_filedialog` | Desktop `rfd` file/folder dialog wrapper with Android delegate |
| `tdm-android` | `crates/android` | `cdylib:mdm` | Android JNI + `android_main` entry point (`com.misterdownloadmanager.android`) |
| `tdm-labserver` | `crates/labserver` | `lib:tdm_labserver`, `bin:labserver`, `test:http` | Local fault-injecting HTTP/HTTPS/FTP/FTPS/SOCKS test server + fake site hosts (Drive, MediaFire, Rapidgator, LuluStream, GitHub/HF, HLS/DASH) |

Excluded from the root workspace (`exclude = ["fuzz"]`) is `fuzz/` (`tdm-fuzz`, 9 libFuzzer targets).

### 2.2 Application Entry Points

1. **Desktop GUI (`crates/app/src/main.rs` -> `crates/app/src/lib.rs::main`)**:
   - Windows GUI subsystem (`#![windows_subsystem = "windows"]`).
   - Early startup checks: `win32::source_address()`, `win32::long_paths_enabled()`, `--cli` handoff (`tdm_cli::launched`), `--forget-sign-ins`, `--headless` (`headless::asked`), and `--crash-monitor` (`tdm_crash::MonitorArgs::parse`).
   - Acquires `tdm_ipc::instance_lock()` and Windows named mutex `MisterDownloadManager.Running`, then binds `tdm_ipc::serve()` on `127.0.0.1:0` and launches eframe (`Direct3D 12` default on Windows x64/ARM64; `OpenGL` on x86/Linux/macOS).
2. **CLI Launcher (`crates/cli/src/main.rs`)**:
   - `misterdownloadmanager-cli.exe` finds sibling `misterdownloadmanager.exe`, spawns it with `--cli=<launcher_pid>`, and on Windows `win32::cli_console` attaches to the parent console.
3. **Native Messaging Host (`crates/nmhost/src/main.rs`)**:
   - `misterdownloadmanager-nmhost.exe` handles stdin/stdout 4-byte length-prefixed JSON from allowlisted browser extension IDs (`our_caller`), launching `misterdownloadmanager.exe /fromhost` detached when needed, or performs `--register` / `--unregister` / `--repair`.
4. **MCP Server (`crates/mcp/src/main.rs`)**:
   - `misterdownloadmanager-mcp.exe` speaks MCP over stdio (`rmcp`) and forwards automation commands to the running app via `tdm-ipc`.
5. **Headless & Remote Control (`crates/app/src/headless.rs`, `crates/remote/src/lib.rs`)**:
   - `misterdownloadmanager --headless` drives `App::tick` on a bare `egui::Context` without a window, exposing `tdm-remote` HTTPS control on port `8463`.
6. **Crash Monitor (`crates/crash/src/monitor.rs`, `crates/app/src/crashui.rs`)**:
   - Spawned as a companion process (`--crash-monitor`), communicates over `temp_dir()/tdm-crash-{pid}.sock`, captures out-of-process minidumps on crashes or UI freezes, and renders `"misterdownloadmanager-crash"`.

---

## 3. Dependencies & Toolchain Analysis

### 3.1 Locked Package Summary (`Cargo.lock`)

- **Total locked packages:** **969** in root `Cargo.lock` (plus **445** in `fuzz/Cargo.lock`).
- **Git-patched / pinned repositories (35 packages in root `Cargo.lock`):**
  1. `anefzaoui/egui.git` (`rev = 249819b7e9b37c515f1d13e15a92f1961ed7d886`, 11 crates): `egui`, `eframe`, `egui-winit`, `egui_glow`, `egui-wgpu`, `egui_extras`, `ecolor`, `emath`, `epaint`, `epaint_default_fonts`, `egui_system_font_provider`. Carries fixes for minimized dialog panics, AccessKit tree timing, Direct3D adapter/texel handling, hidden-at-startup tray launches, clipboard locking (`lock_system_clipboard`), `gl_paint_failed` recovery, and resize sizing.
  2. `anefzaoui/rqbit.git` (`rev = 3a84fb8d0abf3c5ee936a0833b88073bc5509a29`, 11 crates): `librqbit` `9.1.0` and sub-crates. Adds live per-torrent rate limits, `bind_ip`, custom `configure_http_client`, `peer_filter`, `Session::network_changed`, Windows `close_files` / `on_file_completed` read-only handle management, and path sanitization.
  3. `anefzaoui/wgpu.git` (`rev = 1c6f336e239ff7bc46b4dec194f1d96d3d4f8e04`, 9 crates): `wgpu` `30.0.1` stack with `DXGI_SCALING_NONE` on Direct3D 12 swap chains to prevent dialog stretch glitches while resizing.
  4. `storytold/craft-libs` (`rev = 3eb5b528b08211844bc5c95c5a4fd169894d52ff`, 2 crates): `craft-atomic` and `craft-i18n`.
  5. `storytold/winit.git` (`rev = a517b3846ee8457d84ee4975110bfda6797c44dc`, 1 crate): `winit 0.30.13`.
  6. `ikatson/librqbit-utp.git` (`rev = 06e1c53c8df6edb2830d6aab64a6d4bed8479908`, 1 crate): `librqbit-utp 0.7.0` with Windows closed-port / oversized-datagram uTP fix.

> **Audit Note (`fuzz/` lockfile drift):** `fuzz/Cargo.toml` and `fuzz/Cargo.lock` still pin an older `anefzaoui/rqbit.git` revision (`ee59e8ae...`) and `craft-libs` (`1a11a489...`) compared to the root workspace (`3a84fb8d...` and `3eb5b528...`).

### 3.2 Key Native & Runtime Dependencies

- **TLS / Crypto / Anti-Bot:** `wreq 0.16.3` + `wreq-util 0.2.1` (compiles **BoringSSL** from source via CMake + C/C++ compiler + `libclang` + `NASM` on Windows x64/x86), `rustls 0.23.46` (`aws-lc-rs`, with `AWS_LC_SYS_NO_JITTER_ENTROPY=1` in `.cargo/config.toml`), `rustls-platform-verifier`, `reqwest 0.13.5`, `suppaftp 12.2.1`, `hickory-resolver 0.26.3`.
- **JS Evaluation:** `rquickjs` (used by `tdm-engine` for PAC scripts and `tdm-cnl` for Click'n'Load `jk` keys; requires `libclang` on 32-bit x86 Windows and Android).
- **Windows FFI:** `windows-sys 0.61.2` + `windows 0.62` (DirectWrite, DXGI, WinRT Share `DataTransferManagerInterop`), `win32job`, `winresource 0.1` (`build-dependencies`).

### 3.3 Current Build Host Readiness (`d:\Project-Code\TDM`)

Checked directly on this machine during audit:
- **Present:** `rustc 1.100.1`, `cargo 1.100.1` (`stable-x86_64-pc-windows-msvc`), `git 2.45.1`, Visual Studio 2022 BuildTools, `cmake.exe` (`C:\Program Files\CMake\bin\cmake.exe`).
- **Missing on PATH / Not Installed:** `nasm.exe` (required by BoringSSL/AWS-LC on x64/x86), LLVM `libclang.dll` (required by `wreq`/BoringSSL bindgen), Inno Setup 6 (`ISCC.exe`), `python`/`python3` (only Windows Store alias present), and `node` (`Node 22` needed for extension tests/e2e).

---

## 4. Windows-Specific Issues, Workarounds & Risks

The upstream repository has already engineered deep Windows solutions, alongside several active or latent Windows edge cases that TDM must preserve or address:

1. **Direct3D 12 vs. OpenGL Driver Instability (`renderer.rs`, `softgl.rs`, `crashui.rs`):**
   - `wgpu` DX12 pipeline creation can fail on certain NVIDIA drivers (`"The parameter is incorrect"`), and `wgpu-core` can panic inside `PendingWrites::activate` on `DXGI_ERROR_DEVICE_REMOVED`. MDM catches these via its panic hook (`renderer::lost_panic`), tracks failed starts with a 10-second watchdog, and falls back to OpenGL.
   - Where only Microsoft Basic Render Driver / WARP (`DXGI_ADAPTER_FLAG_SOFTWARE`) is present (VMs, Windows Server), `tdm-app` delay-loads `opengl32.dll` (`/DELAYLOAD:opengl32.dll` in `crates/app/build.rs`) and offers on-demand download of Mesa `llvmpipe` (`opengl32.dll`, `libgallium_wgl.dll`).
   - 32-bit Windows (`x86`) defaults to OpenGL rather than DX12 (`settings.rs`).
2. **Custom Title Bar, DWM & Legacy Frame Metrics (`build.rs`, `win32.rs`):**
   - `crates/app/build.rs` links with `/SUBSYSTEM:WINDOWS,5.02` so fixed dialogs keep 3 px borders / 26 px captions instead of modern invisible 8 px padding.
   - Custom-themed windows (`Metro`, `Adwaita`, `Breeze`, `Luna`, `Aero`, `Aqua`, `Emerald`) strip `WS_CAPTION` and toggle `DWMNCRP_DISABLED` during minimize/maximize/fade animations to avoid black bands on Windows 10 and Windows 11 Insider build `22635` and white caption flashes (`win32.rs:1601-1732`).
   - `AdjustWindowRectExForDpi` + post-creation client-rect verification (`size_to_client`) prevents clipped dialog buttons across display scaling factors.
3. **Antivirus / EDR Disk Stalls & IAT Hooking (`win32.rs`, `diskwatch.rs`, `engine/src/slowdisk.rs`):**
   - Bitdefender (`bdhkm64.dll`, `atcuf64.dll`) and Windows Defender can stall `CreateFileW` / `MoveFileExW` / `DeleteFileW`. `win32::watch_disk` patches the process IAT to measure disk call stalls on the UI thread, and `engine` uses `craft_atomic::retry_rename` and `FILE_DISPOSITION_FLAG_POSIX_SEMANTICS`.
   - `ROADMAP.md` still notes (`🔍`) that starting/resuming downloads, finished-file renames, and link additions without Download File Info still perform disk checks that can block briefly on slow drives.
4. **CRT & Windows 7 / Older Build Artifacts:**
   - `.cargo/config.toml` and `tools/installer/build.ps1` statically link the CRT (`+crt-static`) so `VCRUNTIME140.dll` is never required.
   - `win32::load_mesa` retains a `LOAD_WITH_ALTERED_SEARCH_PATH` fallback for systems missing `KB2533623`, even though `mdm.iss` sets `MinVersion=10.0`.
5. **Windows System Proxy (WPAD) Gap (`ROADMAP.md`, `win32.rs:6349`):**
   - `WinHttpGetIEProxyConfigForCurrentUser` reads manual proxy settings and explicit PAC URLs, but Windows **"Automatically detect settings" (WPAD)** is not yet supported.
6. **External Helper Gaps on Windows:**
   - **32-bit Windows (`x86`)** has no MDM-managed `ffmpeg` download (`crates/tools/src/ffmpeg.rs` only serves `win64` and `winarm64`) and requires users to supply their own `ffmpeg` and uses Node `22.x` instead of `26.x`.
   - **BtbN LGPL `ffmpeg` builds** omit `libx264` (`part::exact_args` falls back to `libopenh264`, `mpeg4`, or `libvpx-vp9`).
   - **7z / RAR extraction** depends on user-installed 7-Zip / PeaZip / NanaZip (`crates/extract/src/external.rs`) because UnRAR's license is incompatible with GPL-3.0.
7. **Code Signing & SmartScreen:**
   - Upstream CI references SignPath (`ci/signpath-signing` branch, `MDM_SIGN_COMMAND` in `build.ps1`), but default local/release builds are unsigned, triggering Windows Defender SmartScreen warnings until TDM obtains an EV/OV or trusted signing certificate.
8. **Minor Installer Registry Casing Discrepancy (`tools/installer/mdm.iss`):**
   - `mdm.iss:148, 251` uses `MisterDownloadManager.torrent` (lowercase `t`) while `mdm.iss:169` and `crates/app/src/win32.rs:6409` use `MisterDownloadManager.Torrent` (uppercase `T`). Windows registry keys/ProgID comparisons in `usUninstall` (`Value = 'MisterDownloadManager.torrent'`) are case-sensitive in Inno Pascal `=` comparison (`CompareText` should be used, as line 255 does).
9. **Browser Extension Store & Native Messaging Dependencies:**
   - Edge Add-ons and Opera Add-ons store IDs are still placeholders (`OTHER_STORE_IDS = ["EDGE_ADDONS_ID_PENDING", "OPERA_ADDONS_ID_PENDING"]` in `crates/ipc/src/extension.rs`); Edge and Opera currently rely on the Chrome Web Store ID (`STORE_ID`) or unpacked extension (`UNPACKED_ID`).
   - `WOW6432Node` (`Machine32`) stale keys must continue to be purged during `--all-users` registration (`crates/nmhost/src/main.rs`) because 64-bit browsers check 32-bit registry paths first.

---

## 5. Missing / In-Progress Functionality (`ROADMAP.md` & Code Audit)

Based on direct inspection of `ROADMAP.md` (lines 2429–2502) and source code:

1. **Being Built (`🔄`):**
   - **Per-site anti-bot cooldown** (`#2024`): pause all downloads from a domain for escalating intervals (2, 5, 15, 30 min) after a bot-check refusal.
   - **Tray icon downloads panel** (`#1365`): left-click popup on the tray icon showing active downloads with Pause/Resume/Cancel (`crates/app/src/traypanel.rs` is present in source, marked draft/in-review).
   - **Add Torrent enhancements** (`#965`, `#1121`, `#517`): option to omit outer folder for multi-file torrents with shared-destination ownership safeguards, and pre-start rename row.
   - **Linux completeness** (`#164`): Orca screen reader support, Flatpak browser integration, native Wayland popup positioning, Vulkan default.
   - **Safari extension notarized/signed testing** and **Android app** release packaging.
2. **Known Bugs Being Investigated (`🔍`):**
   - Windows WPAD ("Automatically detect settings") proxy discovery (`#1448`).
   - Slow-disk synchronous checks on the UI thread when starting/resuming or adding links without Download File Info (`#743`).
   - Handing pasted links (not originating from a browser click) back to the browser when Cloudflare/bot challenges fail (`#1494`).
   - `wreq` BoringSSL TLS impersonation lagging behind Chrome 150+ (`#1494`).
   - Post-wake UI unresponsiveness up to 30 seconds while minimized in tray (`#574`, `#613`, `#304`).
3. **TDM-Specific Gaps for a Branded Windows Release:**
   - No TDM artwork, `.ico`, extension store listings, GPG release key, or Windows Authenticode code-signing setup exists yet.
   - All URLs, update feeds, crash report target repo, and localization catalogs still point to `anefzaoui/misterdownloadmanager` and `misterdownloadmanager.com`.

---

## 6. Existing Test & Quality Assurance Inventory

| Area | Scope & Location | Count / Coverage |
|---|---|---|
| `tdm-app` unit tests | `crates/app/src/*.rs` (`#[cfg(test)]`) | **689** unit tests across 95 modules (`app.rs`: 95, `win32.rs`: 69, `winui.rs`: 65, etc.) |
| `tdm-app` integration tests | `crates/app/tests/*.rs` | **14** test files (3 active CLI tests + 11 `#[ignore]` Windows/GUI/tray/freeze/IAT/wake tests) |
| `tdm-engine` tests | `crates/engine/src/*.rs` + `crates/engine/tests/*.rs` | Unit tests + **21** integration test files (`e2e.rs`: 106 tests, `browserlike.rs`: 22, `ftp.rs`: 15, etc.) |
| `tdm-tools` tests | `crates/tools/src/*.rs` + `crates/tools/tests/*.rs` | Unit tests + **8** integration files (`fake_ytdlp.rs`, `hls_media.rs`, `gallery_dl.rs`, `relay.rs`, etc.) |
| `tdm-torrent` tests | `crates/torrent/src/*.rs` | Extensive async swarm/storage/names/blocklist/tracker unit & integration tests |
| Other crate tests | `cli`, `ipc`, `nmhost`, `remote`, `mcp`, `crash`, `debrid`, `extract`, `cnl`, `geo`, `labserver` | Unit + integration suites (`nmhost/tests/host.rs`: 11, `crash/tests/e2e.rs`: 6, `debrid/tests/`: 5 files, `remote/tests/server.rs`: 2, `mcp/tests/stdio.rs`: 2, `cli/tests/launcher.rs`, `labserver/tests/http.rs`) |
| Browser extension tests | `tools/extension/test.mjs`, `e2e.mjs`, `check-pack.mjs` | Mock-API unit tests + real headless CDP/BiDi browser E2E (`chrome`, `brave`, `edge`, `helium`, `firefox`, `waterfox`) |
| Fuzzing | `fuzz/fuzz_targets/*.rs` | **9** libFuzzer targets (`hls`, `ytdlp_json`, `web_page`, `file_name`, `torrent`, `signature`, `click_n_load`, `archive`, `zip_directory`) |
| Supply chain & i18n CI | `tools/security/scan_suspicious.py`, `tools/i18n/extract.py`, `reviewed_guard.py`, `tools/installer/smoke.py` | Automated static supply-chain scan, translation integrity checks, and post-build binary/download smoke tests |

---

## 7. Licensing Obligations (`GPL-3.0-or-later`)

1. **Copyleft Redistribution (GPL-3.0 §4–§6):**
   - TDM is a derivative work of `misterdownloadmanager` (`GPL-3.0-or-later`). Every TDM binary distribution (installer, portable zip, plain zip) **must** remain licensed under `GPL-3.0-or-later` (or compatible GPLv3 terms), include the full `LICENSE` text (`LICENSE.txt`), and provide Corresponding Source (including any modified forks of `egui`, `wgpu`, `librqbit`, `winit`, `craft-libs`, and `librqbit-utp`).
2. **Modification & Attribution Notices (GPL-3.0 §5(a), `ATTRIBUTION.md`):**
   - Modified source files and user-facing legal/About notices must carry prominent notices stating that the software was modified from **Mister Download Manager** by **Ahmed Nefzaoui** (and contributors, including **Pavan Kalyan Neerukonda** for Android), with dates/changelog of modifications.
   - Original copyright notices must be preserved alongside new Tiya Download Manager copyright statements.
3. **Third-Party Crate & Asset Attributions (`ATTRIBUTION.md`, `website/content/third-party.tsv`):**
   - Must ship `ATTRIBUTION.md` (`ATTRIBUTION.txt`) preserving attributions for all **762** third-party Rust crates and bundled assets:
     - **Icons:** Lucide (`ISC`), Tango (`Public Domain`), Silk (`CC BY 2.5` — requires attribution), Fluent UI System Icons (`MIT`), Adwaita (`LGPL-3.0`), Breeze (`LGPL-3.0-or-later`), flag-icons (`MIT`), browser logos (`MIT` / `GPL-3.0` / `MPL-2.0` / `BSD-3-Clause` + trademark notices).
     - **Geolocation:** DB-IP IP-to-Country Lite (`CC BY 4.0` — requires `"IP Geolocation by DB-IP"` + link to `https://db-ip.com`).
     - **External / On-Demand Binaries:** Do **not** bundle UnRAR/7-Zip code into GPL desktop binaries; keep `ffmpeg` (LGPL-2.1-or-later), `yt-dlp` (Unlicense), and Mesa `llvmpipe` (`MIT` + `Apache-2.0 WITH LLVM-exception`) as external / user-approved downloads unless full GPL/LGPL source-offer requirements are met.
     - **App Icon Replacement:** Replace `art/Mister Download Manager.png` (`crates/app/assets/icons/app/mdm*`, `extension/icons/icon-*`) with original TDM branding artwork while keeping third-party icon theme attributions intact.
