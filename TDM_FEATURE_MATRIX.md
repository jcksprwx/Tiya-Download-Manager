# Tiya Download Manager (TDM) — Feature Matrix

Status legend:
- **Implemented:** Complete, production code with unit/integration coverage.
- **Partial / In-Progress:** Active code or tracked work on `ROADMAP.md` (`🔄`) with known unfinished UI/edge work.
- **Experimental / Caveat:** Functional with platform-specific constraints or marked experimental upstream.
- **Missing / Planned:** Not yet implemented (`🔍` / `📋` in `ROADMAP.md` or TDM-specific release gaps).

---

## 1. Core Download Engine (`tdm-engine`, `tdm-debrid`, `tdm-geo`)

| Feature | Crate / Module | Status | Windows Behavior & Notes |
|---|---|---|---|
| Multi-connection segmented HTTP(S) downloads | `tdm-engine` (`download.rs`, `planner.rs`) | Implemented | Dynamic segment splitting; sparse `.mdm.part` via `FSCTL_SET_SPARSE`; atomic `.mdm.json` resume |
| FTP & FTPS (explicit & implicit port 990) | `tdm-engine` (`ftp.rs`) | Implemented | Pooled control/data sessions, `REST` resume, `SIZE`/`MDTM`; implicit `ftps://` unsupported over SOCKS or non-default adapter (use `ftpes://`) |
| Endless streams / live recordings (`Stop & keep`) | `tdm-engine` (`download.rs`), `tdm-tools` | Implemented | Single-stream capture finalized cleanly on user keep |
| Crash-safe resume & atomic file replacement | `tdm-engine` (`state.rs`, `disk.rs`) | Implemented | `craft-atomic` `retry_rename` handles Windows AV/Explorer locks |
| Damaged ZIP byte-range repair | `tdm-engine` (`repair.rs`), `tdm-extract` (`check.rs`) | Implemented | Re-opens only damaged ZIP entry byte ranges via `If-Range` |
| Checksum verification (MD5, SHA-1, SHA-256, CRC-32) | `tdm-engine` (`verify.rs`) | Implemented | Auto-verified from headers/GitHub/Hugging Face digests; `opt-level=3` in dev |
| Browser-like TLS/HTTP2 anti-bot fallback | `tdm-engine` (`browserlike.rs`) | Experimental / Caveat | Uses `wreq` (BoringSSL); requires default features (`NASM`/`libclang`); disabled under `--no-default-features` |
| Site-specific link extractors | `tdm-engine` (`sites/{gdrive,mediafire,rapidgator,lulustream,gofile,archive}.rs`) | Implemented | Pure-Rust page/form/refusal parsers + expiring URL origin refresh |
| Per-site anti-bot cooldown backoff | `tdm-engine` / `tdm-app` | Partial / In-Progress | `ROADMAP.md` `#2024` (`🔄` in review) |
| Pasted-link Cloudflare challenge handoff to browser | `tdm-engine` / `extension` | Missing / Planned | `Alt+click` bypass works; pasted URL handoff still `🔍` (`#1494`); no DRM or challenge bypass |
| Per-host learned connection limits | `tdm-engine` (`hosts.rs`) | Implemented | Adapts concurrency when servers reject/throttle connections |
| Global & per-download speed limiter + idle relaxation | `tdm-engine` (`limiter.rs`), `win32.rs` | Implemented | Windows idle detection via `GetLastInputInfo` |
| Site rules (UA, headers, connections, proxy, browserlike) | `tdm-ipc` (`siterules.rs`), `tdm-app` | Implemented | Wildcard host matching shared across GUI and CLI |
| Proxy support (HTTP/HTTPS/SOCKS4/4a/5, PAC JS) | `tdm-engine` (`pac.rs`), `win32.rs` | Implemented | Reads Windows IE/System manual & PAC URL (`WinHttpGetIEProxyConfigForCurrentUser`) |
| Windows WPAD ("Automatically detect settings") | `win32.rs` / `pacfetch.rs` | Missing / Planned | Explicitly noted as unsupported in `ROADMAP.md` (`🔍`, `#1448`) |
| Custom DNS (Plain, DoT, DoH) & NIC binding | `tdm-engine` (`dns.rs`, `net.rs`) | Implemented | `GetBestRoute2` avoids Windows Firewall UDP-probe prompts; VPN kill switch |
| Debrid unlocker & cloud torrents (5 providers) | `tdm-debrid` (`realdebrid`, `alldebrid`, `premiumize`, `torbox`, `megadebrid`) | Experimental / Caveat | Marked "experimental" in `README.md`; secrets stored in Credential Manager |
| Offline server GeoIP & country flags | `tdm-geo`, `crates/app/src/whereis.rs` | Implemented | Zero network lookups; embedded DB-IP Lite + 250-flag atlas |
| Windows `:Zone.Identifier` Mark-of-the-Web | `win32.rs` (`mark_downloaded`) | Implemented | Respects `Policies\Attachments\SaveZoneInformation` |
| Slow-disk non-blocking UI & IAT stall watchdog | `win32.rs` (`watch_disk`), `diskwatch.rs` | Partial / In-Progress | Active IAT stall detection; some start/resume disk checks still synchronous (`🔍` `#743`) |

---

## 2. Browser Integration (`extension/`, `tdm-nmhost`, `tdm-ipc`)

| Feature | Crate / Module | Status | Windows Behavior & Notes |
|---|---|---|---|
| MV3 extension (Chrome, Edge, Brave, Opera, Vivaldi, Helium) | `extension/manifest.json`, `background.js`, `options.rs` | Implemented | Intercepts downloads (`onDeterminingFilename`), cookies, POST forms, headers; `"Vivaldi" => "vivaldi"` cookie profile mapped; Vivaldi shares Chrome extension identity/capture toggle in `extension.rs` & `capture::browser_named` |
| Firefox & Gecko forks (Zen, LibreWolf, Floorp, Waterfox) | `extension/manifest.firefox.json`, `background.js` | Implemented | `onCreated` pre-dialog capture; optional `proxy` permission |
| Safari Web Extension + native relay | `extension/manifest.safari.json`, `tools/safari/` | Experimental / Caveat | macOS-only; pending live Safari + Developer ID signing verification (`🔄`) |
| Floating `<video>`/`<audio>` download button | `extension/video.js` | Implemented | Shadow DOM overlay + quality lookup + site feed extractors |
| Toolbar popup (Downloads, This page, Settings) | `extension/popup*.js` | Implemented | Live 1s `connectNative` feed, file icons, Open/Folder/Copy/Share actions |
| Browser proxy/VPN extension forwarding | `extension/background.js`, `popup.js` | Implemented | Opt-in switch sends browser proxy/PAC rules to app |
| Page image harvester & "Download all links" | `extension/background.js`, `crates/app/src/linkparts.rs` | Implemented | Chunks >1 MB lists cleanly across native messaging limit |
| `Alt+click` browser bypass & `magnet:` capture | `extension/page.js` | Implemented | Leaves challenged links to browser; routes clicked magnets to app |
| Windows & Unix Native Messaging registration (`--register`) | `tdm-nmhost`, `tdm-ipc` (`browsers.rs`), `crates/app/src/unix.rs` | Implemented | HKCU/HKLM64 + `WOW6432Node` cleanup across Chrome/Chromium/Edge/Brave/Mozilla; Unix `host_program()` prefers `TiyaDownloadManager-nmhost` with fallback to `misterdownloadmanager-nmhost` |
| Native host ID & store distribution IDs | `extension/background.js`, `crates/ipc/src/extension.rs` | Partial / In-Progress | `com.misterdownloadmanager.host`, CWS/AMO IDs, and `https://misterdownloadmanager.com/` regexes preserved for extension compatibility; `EDGE_ADDONS_ID_PENDING` and `OPERA_ADDONS_ID_PENDING` remain placeholders; Opera macOS/Linux host folders unverified |

---

## 3. Video, Audio, Galleries, Torrents & Link Grabber (`tdm-tools`, `tdm-torrent`, `tdm-extract`, `tdm-cnl`)

| Feature | Crate / Module | Status | Windows Behavior & Notes |
|---|---|---|---|
| Video page lookup & quality picker (`yt-dlp`) | `tdm-tools` (`video.rs`, `resolve.rs`, `manifest.rs`) | Implemented | Uses `yt-dlp` helper + JS runtime (`node`/`deno`/`qjs`); subtitle, audio extraction, playlist, and quality selection; respects site authorization/DRM boundaries |
| Hybrid multi-connection HLS/DASH/stream fetching | `tdm-tools` (`streams.rs`, `pieces.rs`, `part.rs`) | Implemented | Fetches segments via `tdm-engine`, AES-128-CBC decrypts non-DRM keys, muxes with `ffmpeg` |
| Managed `ffmpeg` & `node` auto-updater | `tdm-tools` (`ffmpeg.rs`, `node.rs`, `autoupdate.rs`) | Experimental / Caveat | `ffmpeg` auto-installs BtbN LGPL builds only on Windows `x86_64`/`aarch64` (signed `ffmpeg-builds.txt` or `MDM_FFMPEG_LIST`); Windows `x86`, Linux, and macOS require external `ffmpeg`/`ffprobe` on `PATH` or `Helpers...` |
| `gallery-dl` image gallery downloader & Tasks menu | `tdm-tools` (`gallery.rs`), `crates/app/src/{app,gallerydlg}.rs` | Experimental / Caveat | Wired via `Tasks -> Download &gallery...` (`Cmd::GalleryPage`); auto-installs on Windows (`x86`/`x64`/`arm64`) and Linux `x64`; `None` on macOS and Linux ARM64 |
| Helper adapter binding (`Relay` proxy) | `tdm-tools` (`relay.rs`) | Implemented | Forces `yt-dlp`/`ffmpeg`/`gallery-dl` over selected VPN/NIC |
| BitTorrent & magnet links (`librqbit`) | `tdm-torrent`, `crates/app/src/{progress,app}.rs` | Implemented | Selective files, `.parts` boundary files, IP blocklists, public trackers; `Download in order` & `First and last pieces first` wired in `TTab::General` (`Action::TorrentInOrder`, `Action::TorrentEndsFirst`); `MIN_RATE = 16 * 1024` (16 KiB/s floor); v1 meta; SOCKS5-only proxy (disables uTP/DHT/LSD/UPnP/UDP trackers while proxied); `reannounce` pauses/unpauses briefly |
| Torrent RSS feed auto-downloader | `crates/app/src/{rss,rssdlg,app}.rs` | Implemented | Regex filtering + auto/manual download (`rss_fetch`, `rss_look_up`, `Act::Download`) using `request_parts` (site logins/rules/proxy), `from_magnet` propagated through `RssEvent::Looked` to `rss_add`, and relative `r.folder` resolved against `self.downloads` |
| Add Torrent: omit outer folder & pre-start rename | `tdm-torrent` / `crates/app` | Partial / In-Progress | `ROADMAP.md` `#965`/`#1121`/`#517` (`🔄` in review) |
| Link Grabber & batch/clipboard monitoring | `crates/app/src/{grabber,batch,clipbatch,clipboard,app}.rs` | Implemented | Range expansion, HTTP/FTP folder trees, GitHub releases, Hugging Face repos; Ctrl+V paste checks `known_urls` duplicates; `grabber_checks` runs `grabber_reads` even when `grabber_check == false`; `grabber_reads` reports non-hub fetch errors |
| Remote HTTP `.zip` selective file preview & fetch | `tdm-engine` (`remotezip.rs`), `crates/app/src/zippreview.rs` | Implemented | Fetches central directory only + extracts ticked entries (verified by `zippreview::tests::lists_and_picks_entries_from_remote_zip`) |
| Archive extraction (ZIP/TAR/GZ/XZ; 7z/RAR via 7-Zip) | `tdm-extract` | Implemented | Path-traversal & ADS-safe staging; delegates 7z/RAR to installed `7z.exe`/`NanaZipC.exe` |
| Click'n'Load v2 listener (`127.0.0.1:9666`) | `tdm-cnl` | Implemented | `rquickjs` + AES-128-CBC + per-site rate limits + SSRF guard |

---

## 4. Desktop UI, Windows Integration, Automation & Updates

| Feature | Crate / Module | Status | Windows Behavior & Notes |
|---|---|---|---|
| Modern TDM UI (sidebar views, toolbar, live search, 17-col table, quick actions) | `crates/app/src/{app,list,categories,droptarget,winui}.rs` | Implemented | Left sidebar categories & queue filters, custom resizable columns, Light/Dark/System themes, custom accent color, Compact/Comfortable density, OLE drag-in/out |
| Built-in & custom themes | `crates/app/src/{theme,palette,derive,themefile,themeicons}.rs` | Implemented | Custom Windows title bars with Snap Layouts (`HTMAXBUTTON`) + `/SUBSYSTEM:WINDOWS,5.02` dialogs |
| DirectWrite Classic & Smooth text + 100–200% zoom | `win32.rs` (`classic_text`), `scale.rs` | Implemented | GDI-classic hinted mode + CJK fallback + `egui_system_font_provider` |
| Direct3D 12 + OpenGL + Mesa `llvmpipe` fallback | `renderer.rs`, `softgl.rs`, `win32.rs` | Implemented | `/DELAYLOAD:opengl32.dll`; auto-fallback on driver loss; on-demand Mesa download |
| Queues, Scheduler, Wake-from-sleep & Post-completion actions | `crates/app/src/{queue,scheduler,wake,finish,app}.rs` | Implemented | Windows wake timers (`SetWaitableTimer`), `PowerCreateRequest`, shutdown/sleep/exit; `tick_queues` `sch.start_at` plays sound and clears `stopped_by_hand` consistently with manual `start_queue` |
| View arrangement & tray toggles | `crates/app/src/app.rs` | Implemented | `View -> &Tray icon` (`tray_icon_menu()`, `Cmd::ToggleMinimizeToTray`/`ToggleCloseToTray`/`ToggleTrayPanel`) and `arrange_menu` `"By R&eferer"` (`SORT_REFERER`) / `"By Parent &Web Page"` (`SORT_PAGE`) |
| Fullscreen / Game / Presentation pop-up suppression | `win32.rs` (`pop_ups_wait`) | Implemented | `SHQueryUserNotificationState` + session lock + multi-monitor fullscreen fallback |
| Windows Taskbar progress & Shell file icons/thumbnails | `win32.rs` (`TaskbarProgress`, `file_icon`, `thumbnail`) | Implemented | `ITaskbarList3`, `SHGetImageList`, `IShellItemImageFactory` |
| System tray icon & notification-area panel | `crates/app/src/{tray,traypanel}.rs` | Implemented | Tray icon, menu, and tray downloads panel toggled via `View -> &Tray icon` and Options |
| Accessibility (UI Automation / Narrator / NVDA) | `winui.rs`, `eframe` AccessKit | Implemented | Full keyboard navigation; `SYSTEM_SPEAKS` suppresses duplicate caption-button alerts |
| 87 Languages + RTL mirroring | `i18n/*.tsv`, `crates/app/build.rs`, `i18n.rs` | Implemented | Brotli-packed catalogs; most non-English rows remain `#, machine` |
| Portable mode, data dir & legacy migration | `tdm-ipc` (`data_dir`, `migrate_legacy_data`, `copy_dir_recursive`) | Implemented | Migrates `downloads.json`, `rss.json`, `public-trackers.json`, `blocklist.p2p`, and `torrents/` from legacy `misterdownloadmanager`/`idmnext` dirs |
| CLI & IDM-compatible switches (`/d`, `/p`, `/f`, `/s`, `/q`, `/exit`, `--cli`) | `crates/cli/src/lib.rs`, `tdm-ipc` | Implemented | `TiyaDownloadManager-cli` attaches parent Windows console; `--json` outputs valid JSON (`{"ok":true}`) on `ask()`/`act()` `ok` replies |
| Local Automation API, HTTPS Remote Control & MCP server | `crates/app/src/{options,app}.rs`, `tdm-ipc`, `tdm-remote`, `crates/mcp/src/lib.rs` | Implemented | Port `8463` paired web UI + stdio MCP server + `Options -> Remote -> Enable Local Automation API and MCP server` (`automation_api`); case-insensitive queue/category matching; consistent `start_queue`/`stop_queue` gating |
| Headless server mode (`--headless`) | `crates/app/src/headless.rs` | Implemented | Runs `App::tick` without GUI window |
| Out-of-process crash/freeze reporter & symbols | `crates/crash/src/report.rs`, `crates/app/src/{crash,crashui}.rs` | Implemented | Captures minidumps & symbolicates; TDM crash report banner & descriptions |
| Signed in-app auto-updater (`Update now`) | `crates/app/src/update.rs`, `crates/tools/src/update.rs` | Implemented | Verifies `SHA256SUMS.txt` + OpenPGP `.sig` before applying |
| Windows Inno Setup installer (`x64`, `arm64`, `x86`) | `tools/installer/mdm.iss`, `build.ps1` | Implemented | Per-user or all-users, 87 installer languages, `.torrent`/`magnet:` associations; Linux/macOS scripts (`build-linux.sh`, `build-macos.sh`, `PACKAGED_HOST`) retain legacy `misterdownloadmanager*` package names |
| Android port | `crates/android`, `android/` | Partial / In-Progress | Preview builds from source; release CI landed, not yet published (`🔄`) |
| Windows Authenticode Code Signing | `tools/installer/build.ps1`, `.github/workflows/release.yml` | Missing / Planned | Hooked via `MDM_SIGN_COMMAND` / SignPath, requires TDM signing certificate |

---

## 5. Five-Domain Parity Remediation Summary

| Domain | Verified & Connected in TDM Parity Pass |
|---|---|
| **Download Engine** | Legacy migration of `downloads.json`, `rss.json`, `public-trackers.json`, `blocklist.p2p`, and recursive `torrents/` in `tdm-ipc` (`migrate_legacy_data`); scheduled queue starts (`sch.start_at`) clear `stopped_by_hand` and play queue sound consistently with manual `start_queue`; `arrange_menu` wired for `By Referer` (`SORT_REFERER`) and `By Parent Web Page` (`SORT_PAGE`). |
| **Browser** | `"Vivaldi" => "vivaldi"` wired in `cookie_browser_at` (`options.rs`); Unix `host_program()` prefers `TiyaDownloadManager-nmhost` with fallback to `misterdownloadmanager-nmhost`; `com.tiya.downloadmanager.desktop` used for torrent MIME registration while accepting both desktop IDs in `torrent_handler_is_ours()`. |
| **Media** | `Tasks -> Download gallery...` (`Cmd::GalleryPage`) connected to `GalleryDialog`; `--yt-dlp` / `ffmpeg` / `gallery-dl` helper integrations and `request_parts` proxy/header plumbing preserved without DRM or auth bypasses. |
| **Torrent** | Sequential order (`Download in order` -> `Action::TorrentInOrder`) and boundary priority (`First and last pieces first` -> `Action::TorrentEndsFirst`) connected in `TTab::General` (`progress.rs` -> `app.rs`); RSS fetch/lookup/manual download use `request_parts`, propagate `from_magnet`, and resolve relative `r.folder` against `self.downloads`. |
| **Utilities** | Link Grabber Ctrl+V paste duplicate detection via `known_urls` / `set_known` + non-hub `grabber_reads` error reporting + `grabber_reads` active even when `grabber_check == false`; `View -> Tray icon` menu wired to `minimize_to_tray`/`close_to_tray`/`tray_panel`; `Options -> Remote` checkbox wired to `automation_api`; CLI `--json` returns valid JSON (`{"ok":true}`); MCP `start_queue`/`stop_queue` gating unified & TDM-branded; crash report banner & descriptions branded to TDM; `zippreview::tests::lists_and_picks_entries_from_remote_zip` added. |

---

## 6. Runtime Dependencies & Verified Limitations

- **External Helpers:** `yt-dlp` (+ `node`/`deno`/`qjs`), `ffmpeg`/`ffprobe`, `gallery-dl`, and `7z.exe`/`NanaZipC.exe` are external/optional tools depending on media/archive format.
  - `ffmpeg` auto-download is supported only on Windows `x86_64` and `aarch64` (`crates/tools/src/ffmpeg.rs`). Windows `x86`, Linux, and macOS require `ffmpeg`/`ffprobe` on `PATH` or configured via `Helpers...`.
  - `gallery-dl` auto-installs on Windows (`x86`/`x64`/`arm64`) and Linux `x64`, and returns `None` on macOS and Linux ARM64 (`crates/tools/src/gallery.rs`).
- **Build Feature Caveat (`--no-default-features`):** Workspace verification without `NASM`, `libclang`, or `ISCC` installed builds and tests with `--no-default-features` (omitting `wreq`/BoringSSL browser-like TLS impersonation and Inno Setup packaging).
- **Protocol & Engine Limits:**
  - `ftps://` implicit TLS is unsupported over SOCKS proxies or non-default adapters (`use ftpes://`).
  - BitTorrent rate limits have a `MIN_RATE` floor of `16 * 1024` bytes/s (16 KiB/s) in `librqbit` (`crates/torrent/src/lib.rs`), use BitTorrent v1 metadata, and SOCKS5 proxies disable uTP/DHT/LSD/UPnP/UDP trackers while active.
- **Browser Store & Placeholder Limits:**
  - `Options -> Browsers`: `"Add browser..."` and browser context-menu `"Edit..."` remain disabled upstream placeholders (`extension` owns the browser context menu).
  - Upstream native messaging host ID (`com.misterdownloadmanager.host`), CWS/AMO extension IDs, and `https://misterdownloadmanager.com/` origin regexes remain preserved for browser compatibility; Edge and Opera add-on store IDs remain `*_PENDING` placeholders.
- **Non-Windows Packaging Scripts:** `tools/installer/build-linux.sh`, `tools/installer/build-macos.sh`, and `crates/nmhost/src/main.rs` (`PACKAGED_HOST`) still reference `misterdownloadmanager*` package names.
- **Compliance:** TDM never bypasses DRM, paywalls, or site authentication; protected media requires valid user-supplied cookies/sessions via browser or site rules.
