# Tiya Download Manager (TDM) — System Architecture

This document maps the architecture of the existing `misterdownloadmanager` codebase (`0.5.2`) in `d:\Project-Code\TDM`, which will be preserved intact during the transformation into **Tiya Download Manager (TDM)**.

---

## 1. Architectural Principles

1. **Inward Dependency Flow:** UI and integration edges (`crates/app`, `crates/cli`, `crates/mcp`, `crates/nmhost`, `crates/remote`) depend on `crates/engine` and `crates/ipc`. The core download engine (`tdm-engine`) has zero knowledge of `egui`, `eframe`, or Win32 UI.
2. **Strict `unsafe` Isolation:** `[workspace.lints.rust]` sets `unsafe_code = "deny"` across all 17 crates. Platform FFI is isolated to `crates/app/src/win32.rs` (Windows), `crates/app/src/unix.rs` (Linux/macOS), and `crates/app/src/android.rs` (Android), plus narrow Windows spawn flags in `crates/nmhost` / `crates/extract` / `crates/tools` where safe `std::os::windows::process::CommandExt` is used without `unsafe`.
3. **Single-Binary Multi-Mode Host:** `misterdownloadmanager.exe` (future `tiyadownloadmanager.exe`) contains the GUI, headless daemon (`--headless`), CLI implementation (`--cli`), and crash monitor (`--crash-monitor`), while `-cli`, `-mcp`, and `-nmhost` are lightweight companion executables.

---

## 2. Crate Dependency & Process Topology

```mermaid
flowchart TB
    subgraph Browsers["Web Browsers (Chrome, Edge, Brave, Opera, Vivaldi, Firefox, Safari)"]
        EXT["MV3 Extension<br/>(background.js, video.js, page.js, popup.js)"]
    end

    subgraph External["External Clients & Tools"]
        AI["AI Assistant (MCP Client)"]
        PHONE["Phone / LAN Browser"]
        TERM["Terminal / Scripts"]
        TOOLS["External Helpers<br/>(yt-dlp, ffmpeg, gallery-dl, node/qjs, 7z, Mesa)"]
    end

    subgraph CompanionExes["Companion Executables"]
        NMHOST["tdm-nmhost<br/>(Native Messaging Host)"]
        CLIBIN["tdm-cli launcher<br/>(--cli relay)"]
        MCPBIN["tdm-mcp<br/>(Stdio MCP Server)"]
    end

    subgraph MainExe["Main Application Binary (crates/app)"]
        APP["tdm_app::app()<br/>egui / Direct3D 12 / OpenGL<br/>win32.rs | winui.rs | theme.rs"]
        HEADLESS["tdm_app::headless<br/>(--headless event loop)"]
        CLICORE["tdm_cli::main_with<br/>(headless CLI runner)"]
        CRASHMON["tdm_crash + crashui<br/>(--crash-monitor)"]
        REMOTE["tdm-remote<br/>(HTTPS :8463)"]
        CNL["tdm-cnl<br/>(Click'n'Load :9666)"]
    end

    subgraph CoreLibs["Core Engine & Services"]
        IPC["tdm-ipc<br/>(instance.lock, ipc.json, rules)"]
        ENGINE["tdm-engine<br/>(HTTP/FTP segmented + wreq)"]
        TORRENT["tdm-torrent<br/>(librqbit 9.1.0 + .parts)"]
        MTOOLS["tdm-tools<br/>(HLS/DASH, OpenPGP, updater)"]
        DEBRID["tdm-debrid<br/>(5 Debrid APIs)"]
        EXTRACT["tdm-extract<br/>(zip/tar/gz/xz + 7z)"]
        GEO["tdm-geo<br/>(DB-IP + flag atlas)"]
    end

    EXT -- "4-byte LE stdio JSON" --> NMHOST
    NMHOST -- "127.0.0.1 TCP + token" --> IPC
    TERM --> CLIBIN -- "spawns --cli=pid" --> CLICORE
    AI -- "MCP stdio" --> MCPBIN -- "127.0.0.1 TCP + token" --> IPC
    PHONE -- "HTTPS + paired token" --> REMOTE --> APP
    EXT -- "Click'n'Load HTTP POST" --> CNL --> APP
    IPC --> APP
    APP <--> ENGINE
    APP <--> TORRENT
    APP <--> MTOOLS
    APP <--> DEBRID
    APP <--> EXTRACT
    APP <--> GEO
    MTOOLS --> TOOLS
    APP -. "monitored via local socket" .- CRASHMON
```

---

## 3. Application Entry & Single-Instance Dispatch (`crates/app/src/lib.rs`)

1. **Startup Sequence (`tdm_app::main`):**
   - Initializes Windows route lookup (`win32::source_address`) and long-path awareness (`win32::long_paths_enabled`).
   - Checks `tdm_cli::launched(&args)`: if launched as `*-cli` or with `--cli`, attaches parent Windows console (`win32::cli_console`) and runs `tdm_cli::main_with`, then exits.
   - Checks `--forget-sign-ins`: clears Credential Manager / keychain entries (used by Inno Setup uninstall) and exits.
   - Checks `headless::asked(&args)`: starts `--headless` loop (`App::tick` + `tdm-remote`) without initializing `eframe`.
   - Checks `tdm_crash::MonitorArgs::parse(&args)`: runs out-of-process crash/freeze monitor UI (`crashui::monitor_main`).
2. **Single-Instance & Handover:**
   - Acquires file lock `instance.lock` via `tdm_ipc::instance_lock()` and creates Windows named mutex `MisterDownloadManager.Running` (`win32::mark_running`).
   - If another instance already owns the lock, sends CLI/URL/`.torrent`/`magnet:` arguments via `ipc.json` (`127.0.0.1:<port>` + shared token) and exits cleanly (`AllowSetForegroundWindow` lets the existing window surface).
   - Starts `tdm_ipc::serve()` to receive subsequent `/d`, `/p`, `/f`, `/a`, `/n`, `/s`, `/q`, `/h`, `/exit`, `/startup`, `/fromhost`, `/show`, and native-host commands.

---

## 4. Download Engine Architecture (`crates/engine`)

```text
Request / URL
  │
  ├─► sites/* (gdrive, mediafire, rapidgator, lulustream, gofile, archive)
  │     └─► rewrites, form POSTs, refusal parsing, expiring-link origin refresh
  ├─► debrid::AccountUnlocker (if matching debrid host rule)
  │
  ▼
probe() / probe_kept()
  ├─► FirstAsk: IPv4/IPv6 family fallback, UA fallback, browserlike (wreq BoringSSL) on bot challenge
  ├─► Detects size, Accept-Ranges, ETag / Last-Modified, filename (naming.rs Windows sanitization)
  │
  ▼
Download::supervise()
  ├─► Planner (pure state machine): splits largest remaining byte range on worker free
  ├─► Worker × N: persistent HTTP/1.1 connections (or pooled FTP/FTPS sessions via suppaftp)
  │     ├─► Limiter (global + per-download token buckets) & HostLimits (learned concurrency cap)
  │     ├─► Pace / LinkMeter (sheds slow connections without penalizing disk_held stalls)
  │     └─► Writer -> sparse <file>.mdm.part (FSCTL_SET_SPARSE >= 5 MiB) + atomic <file>.mdm.json
  │
  ▼
verify_part() & finish()
  ├─► SHA-256 / SHA-1 / MD5 / CRC-32 verification
  ├─► craft_atomic::retry_rename -> final destination + optional server mtime + Zone.Identifier ADS
  └─► repair::reopen() (optional): re-opens damaged ZIP ranges from kept state
```

Additional `tdm-engine` subsystems:
- **`remotezip.rs`**: Fetches only the EOCD/ZIP64 central directory from HTTP Range servers, previews entries, and selectively extracts chosen files with CRC-32 checks.
- **`folder.rs`**: Breadth-first crawler for FTP (`MLSD`/`LIST`) and HTTP `"Index of"` listings with strict path-traversal rejection.
- **`hub.rs`**: Paginated resolver for Hugging Face repositories and GitHub releases, pulling published SHA-256 digests directly into verification.
- **`pac.rs` + `dns.rs` + `net.rs`**: Embedded `rquickjs` PAC evaluator, DoH/DoT/plain DNS via `hickory-resolver`, and local network adapter binding (`GetBestRoute2` on Windows).

---

## 5. Video, Gallery, Torrent, Debrid & Archive Subsystems

### 5.1 Video & Gallery Pipeline (`crates/tools`)
- **Tool Lifecycle (`autoupdate.rs`, `openpgp.rs`, `ffmpeg.rs`, `mesa.rs`, `node.rs`, `gallery.rs`):** Manages `yt-dlp`, `ffmpeg` (Windows x64/ARM64), `gallery-dl`, `node`/`deno`, and Windows Mesa `llvmpipe`. All MDM-managed downloads verify OpenPGP v4 signatures (pinned keys in `crates/tools/keys/`) or SHA-256 checksums (`SHA256SUMS.txt` + `.sig`, `ffmpeg-builds.txt`) before atomic swap, guarded by `.locks/<tool>.in-use`.
- **Hybrid Video Download (`video.rs`, `manifest.rs`, `streams.rs`, `pieces.rs`, `part.rs`, `partserve.rs`):**
  - Sniffs HLS manifests directly in Rust (`manifest.rs`) or runs `yt-dlp -J` cached in `InfoSlot` (8 MiB max / 32 MiB total).
  - Extracts direct or HLS/DASH stream URLs via `yt-dlp`, downloads media segments through `tdm-engine` / `pieces::download` (with AES-128-CBC decryption and `browserlike` fallback), then invokes `yt-dlp`/`ffmpeg` to mux/embed subtitles, chapters, and thumbnails (`cover.rs`).
  - Clipped downloads (`--download-sections`) use a local authenticated `PartServer` (`127.0.0.1:0`) so `ffmpeg` reads via MDM's multi-connection engine.
  - Adapter-bound tool runs route HTTP(S) traffic through an authenticated localhost `Relay` proxy (`relay.rs`) bound to the chosen interface.

### 5.2 BitTorrent (`crates/torrent`)
- Wraps patched `librqbit 9.1.0` + `librqbit-utp 0.7.0`.
- `AuthorizedStorageFactory` isolates unticked files using `.parts` boundary storage and exposes `close_files` / `on_file_completed` read-only handle management so Windows Explorer/antivirus locks and selective file deletion behave safely.
- Supports sequential streaming priority (first/last pieces first), rarest-first default, `bitv` fast-resume piece maps, IP blocklists (`blocklist.rs`), tracker filtering + public tracker refresh (`trackers.rs`, `public_trackers.rs`), and `.torrent` watch folders (`watch.rs`).

### 5.3 Debrid (`crates/debrid`), CNL (`crates/cnl`), Extract (`crates/extract`), Geo (`crates/geo`)
- **Debrid:** Implements `tdm_engine::Unlocker` for Real-Debrid, AllDebrid, Premiumize, TorBox, and Mega-Debrid, plus cloud-torrent magnet resolution (`torrents.rs`). Secrets are stored via `secrets.rs` (Windows Credential Manager / DPAPI) and redacted from `Debug` output.
- **Click'n'Load v2:** Local Axum server on `127.0.0.1:9666` accepting `/flash/add` and `/flash/addcrypted2`, evaluating `jk` in `rquickjs` and decrypting AES-128-CBC payloads with SSRF loopback/private IP filtering.
- **Extract:** Extracts ZIP/TAR/GZ/XZ in-process and 7z/RAR via user-installed `7z.exe` inside `.tdm-extract-{pid}-{n}` staging directories, blocking `..`, symlinks, and NTFS `:stream` ADS paths.
- **Geo:** Decompresses embedded `ipcountry.bin.xz` (`MDMGEO\x01`) for offline IP-to-country lookup and renders flags from `flags.png`.

---

## 6. Browser Integration (`extension/`, `crates/nmhost`, `crates/ipc`)

```text
Web Page (page.js / video.js)
  │  intercepts Alt+click bypass, magnet: links, <video>/<audio> overlays, social feeds
  ▼
Extension Service Worker / Background (background.js)
  │  evaluates capture rules, cookies, proxy settings, chunks >1 MB link lists (wireSize)
  ├──► Local Mode: chrome.runtime.sendNativeMessage / connectNative("com.misterdownloadmanager.host")
  │       └─► tdm-nmhost.exe (checks allowed extension IDs) ─► tdm-ipc TCP ─► tdm-app
  └──► Remote Mode: HTTPS fetch -> tdm-remote (:8463)
```

- **Windows Registration (`crates/nmhost/src/main.rs`, `crates/ipc/src/browsers.rs`):**
  - Writes `com.misterdownloadmanager.host.json` (Chromium) and `com.misterdownloadmanager.host.firefox.json` (Mozilla) beside `misterdownloadmanager-nmhost.exe`.
  - Registers `HKCU` or `HKLM` (64-bit view, purging `WOW6432Node`) under Chrome, Chromium, Edge, Brave, and Mozilla `NativeMessagingHosts`, plus `Chrome\Extensions\<STORE_ID>`.
- **Popup Live State:** `popup.js` opens a persistent `connectNative` port polling `{"recent": ...}` every 1s (capped at 512 KB including data-URI file icons) and dispatches `open`, `folder`, `copy`, and `share` actions.

---

## 7. Windows UI, Rendering, Theming & Localization (`crates/app`)

### 7.1 Rendering Pipeline (`renderer.rs`, `softgl.rs`, `win32.rs`)
- **Primary Backend (Windows x64/ARM64):** `eframe` with `wgpu` (`Direct3D 12` only, FXC compiler, `DXGI_SCALING_NONE` swapchain patch).
- **Fallback Backend:** `eframe` with `glow` (`OpenGL`), delay-loaded via `/DELAYLOAD:opengl32.dll`.
- **Failure Recovery:** A 10-second startup marker (`renderer.rs`) and panic hook (`crash.rs` -> `renderer::lost_panic`) automatically switch backends on driver crashes, `DXGI_ERROR_DEVICE_REMOVED`, or OpenGL context loss. When only WARP/software adapter is detected, `softgl.rs` offers Mesa `llvmpipe`.

### 7.2 Custom Win32 Shell & Theming (`win32.rs`, `winui.rs`, `theme.rs`, `palette.rs`)
- **10 Built-in Themes:** `Classic` (default Win32 look), `Native` (tracks Windows accent + dark/light + High Contrast), `High contrast`, `Metro`, `Adwaita`, `Breeze`, `Luna`, `Aero`, `Aqua`, `Emerald`, plus user `.toml`/`.json` and Base16/pywal theme files (`themefile.rs`).
- **Title Bar & Dialog Chrome:** Style themes strip `WS_CAPTION` and custom-paint title bars with `HTCAPTION`/`HTMAXBUTTON` (preserving Windows 11 Snap Layouts) while maintaining `/SUBSYSTEM:WINDOWS,5.02` dialog geometry.
- **Text Rendering:** `win32::classic_text` hooks DirectWrite (`IDWriteFactory2`) for GDI-classic hinted rendering (`View -> Text -> Classic`) or symmetric anti-aliased rendering (`Smooth`), with system font fallback via `egui_system_font_provider` (DirectWrite/fontique).
- **Windows Shell Integration:** Taskbar progress (`ITaskbarList3`), Shell image lists (`SHGetImageList`), OLE drag-in (`IDropTarget`) and background-thread OLE drag-out (`SHDoDragDrop`), WinRT share sheet (`IDataTransferManagerInterop`), system idle/fullscreen pop-up deferral, `Zone.Identifier` ADS tagging, and IAT disk stall watchdog.

### 7.3 Localization Pipeline (`i18n/`, `crates/app/build.rs`, `crates/app/src/i18n.rs`)
- **87 Languages:** `i18n/en.tsv` (source of truth) + 86 translation `.tsv` files + `i18n/languages.tsv`.
- At compile time, `crates/app/build.rs` strips `#` comments, concatenates catalogs, Brotli-compresses them (level 11) into `OUT_DIR/catalogs.br`, and embeds flag SVGs from `crates/app/assets/flags/`.
- Full RTL mirroring (`ar`, `fa`, `he`, `ur`, `ug`) via `unicode-bidi` and mirrored layouts in `winui.rs`.

---

## 8. Data Directory & Storage Layout

| Location | Contents |
|---|---|
| `%APPDATA%\misterdownloadmanager\` (installed) or `./data/` (portable) or `$MDM_DATA_DIR` | `downloads.json` (download list + settings, written atomically via `craft-atomic`), `ipc.json`, `instance.lock`, `crash.log`, `extension-seen`, `logs/mdm.log`, `updates/`, `themes/`, `tools/` (`yt-dlp`, `ffmpeg`, `node`, `gallery-dl`, `mesa`, `programs.json`), `work/` (helper temp/cwd), `torrents/` (`session.json`, `listen-port`, `bitv`) |
| `<download_dir>/` | Active `<filename>.mdm.part`, resume metadata `<filename>.mdm.json`, `<filename>.mdm.pieces`, torrent `.parts`, staging `.tdm-extract-*` |
| Windows Registry (`HKCU` / `HKLM`) | `Software\MisterDownloadManager` (`InstallLanguage`, `InstallTorrents`, `Capabilities`), `Software\Classes\MisterDownloadManager.{Torrent,Magnet}`, `Software\RegisteredApplications`, `Run\MisterDownloadManager`, browser `NativeMessagingHosts` keys |
| Windows Credential Manager | `<service>/<account>` entries (`SERVICE = "Mister Download Manager"`) for debrid/site/proxy secrets |
