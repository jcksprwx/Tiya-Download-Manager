# Tiya Download Manager (TDM) — Branding & Rebranding Plan

**Objective:** Transform Mister Download Manager (MDM) into **Tiya Download Manager (TDM)** as a polished, GPL-3.0-compliant Windows desktop application without altering its core architecture, removing crates/modules, breaking browser integration, or replacing working download engines.

---

## 1. Guiding Engineering Principles

1. **Preserve Internal Crate Topology (Rules 3 & 4):** Keep `crates/*` directories and internal crate package names (`tdm-app`, `tdm-engine`, `tdm-cli`, `tdm-ipc`, `tdm-nmhost`, `tdm-remote`, `tdm-mcp`, `tdm-crash`, `tdm-debrid`, `tdm-extract`, `tdm-geo`, `tdm-tools`, `tdm-torrent`, `tdm-cnl`, `tdm-filedialog`, `tdm-labserver`, `tdm-android`) intact to avoid unnecessary churn across hundreds of `use mdm_*` imports while transforming **every user-facing binary, UI, OS registration, extension, network identity, and installer artifact** to Tiya Download Manager.
2. **Protect Structural Invariants:**
   - `MAIN_TITLE` (`crates/app/src/lib.rs:137`) is used by `win32::find_own_window` to locate the main window as dialog owner. Updating `MAIN_TITLE` to `"Tiya Download Manager ..."` keeps internal matching consistent as long as no code hardcodes the old string separately.
   - `crates/app/build.rs` flags (`/SUBSYSTEM:WINDOWS,5.02`, `/DELAYLOAD:opengl32.dll`, `delayimp.lib`) and `.cargo/config.toml` (`+crt-static`, `AWS_LC_SYS_NO_JITTER_ENTROPY=1`) must remain untouched.
3. **Respect GPL-3.0-or-later & Attribution (Rules 8 & 9):** Retain `LICENSE`, preserve all original copyright notices (`Ahmed Nefzaoui`, `Pavan Kalyan Neerukonda`, `ATTRIBUTION.md` third-party entries), and add prominent TDM modification notices and attribution in `Cargo.toml`, PE metadata, `ATTRIBUTION.md`, `CHANGELOG.md`, and the About dialog.

---

## 2. Complete Branding Replacement Inventory

### 2.1 Binaries, Cargo Metadata & Constants

| Area | Current MDM Value / Location | Planned TDM Target | Notes |
|---|---|---|---|
| Desktop GUI exe | `crates/app/Cargo.toml:12` (`misterdownloadmanager`) | `tiyadownloadmanager` (`tiyadownloadmanager.exe`) | Update `APP_ID` (`crates/app/src/lib.rs:125`) to `"tiyadownloadmanager"` |
| Main window title | `crates/app/src/lib.rs:137` (`"Mister Download Manager "`) | `concat!("Tiya Download Manager ", env!("CARGO_PKG_VERSION"))` | Update crash window title (`crashui.rs:143`) & menu window title (`chrome.rs:1722`) |
| CLI launcher exe | `crates/cli/Cargo.toml:17`, `crates/cli/src/lib.rs:847` (`misterdownloadmanager-cli`) | `tiyadownloadmanager-cli` (`tiyadownloadmanager-cli.exe`) | Update `crates/cli/src/main.rs` sibling lookup (`tiyadownloadmanager`) & `tests/launcher.rs` |
| Native host exe | `crates/nmhost/Cargo.toml:12` (`misterdownloadmanager-nmhost`) | `tiyadownloadmanager-nmhost` (`tiyadownloadmanager-nmhost.exe`) | Update `crates/nmhost/src/main.rs` launch target |
| MCP server exe & name | `crates/mcp/src/main.rs`, `crates/mcp/src/lib.rs:339` (`misterdownloadmanager-mcp`) | `tiyadownloadmanager-mcp` / server name `"tiyadownloadmanager"` | Update `crates/mcp/tests/stdio.rs` & docs |
| PE Version Info | `crates/app/build.rs:34-41` (`Mister Download Manager`, `Ahmed Nefzaoui`) | `ProductName`/`FileDescription`: `"Tiya Download Manager"`; `CompanyName`: TDM publisher; `LegalCopyright`: TDM + `"Based on Mister Download Manager (C) 2026 Ahmed Nefzaoui. GPL-3.0-or-later."` | Embed `tdm.ico` |
| Workspace Cargo metadata | `Cargo.toml:7-13` | Preserve `Ahmed Nefzaoui` in `authors` and append TDM maintainer/authors; keep `GPL-3.0-or-later` | Preserves original attribution |

### 2.2 Windows Registry, Mutexes, Paths & Credentials

| Surface | Current MDM Identifier | Planned TDM Target | Notes |
|---|---|---|---|
| Single-instance mutex | `win32.rs:7888` & `mdm.iss:190` (`MisterDownloadManager.Running`) | `TiyaDownloadManager.Running` | Must match exactly between `win32.rs` and Inno Setup `[Code]` |
| Win32 window props | `win32.rs`: `MDM.caption-less.settled`, `MDM.popup`, `MDM share sheet` | `TDM.caption-less.settled`, `TDM.popup`, `TDM share sheet` | Internal window markers |
| Data directory | `crates/ipc/src/lib.rs:475,497` (`misterdownloadmanager`), `MDM_DATA_DIR` | `%APPDATA%\tiyadownloadmanager` (support `TDM_DATA_DIR` with `MDM_DATA_DIR` fallback if desired) | Update `mdm.iss:247` (`{userappdata}\tiyadownloadmanager`) |
| Registry app keys | `HKCU\Software\MisterDownloadManager` (`win32.rs`, `mdm.iss`) | `HKCU\Software\TiyaDownloadManager` (`InstallLanguage`, `InstallTorrents`, `Capabilities`) | Keep `Capabilities` & `RegisteredApplications` (`"Tiya Download Manager"`) aligned |
| ProgIDs | `MisterDownloadManager.Torrent` / `.torrent`, `MisterDownloadManager.Magnet` | `TiyaDownloadManager.Torrent`, `TiyaDownloadManager.Magnet` | Fix case consistency in `tdm.iss` (`CompareText`) |
| Startup Run value | `HKCU\...\Run` -> `MisterDownloadManager` | `TiyaDownloadManager` | Update `win32.rs:6931-6981` & `tdm.iss:141` |
| Credential Manager | `crates/app/src/secrets.rs:32` (`SERVICE = "Mister Download Manager"`) | `"Tiya Download Manager"` | Update `--forget-sign-ins` uninstall cleanup |
| Temp/part file suffixes | `.mdm.part`, `.mdm.json`, `.mdm.pieces`, `.mdm-tmp`, `.tdm-extract-*` | `.tdm.part`, `.tdm.json`, `.tdm.pieces`, `.tdm-tmp`, `.tdm-extract-*` (and retain `.mdm.*` / `.idmnext.*` legacy read migration in `state.rs`) | Prevents broken resumes when migrating existing files |
| Test registry / env prefixes | `Software\MisterDownloadManager-tests\`, `MDM_*` env vars | `Software\TiyaDownloadManager-tests\`; rename user-facing env vars (`TDM_DATA_DIR`, etc.) or support both during transition | Keep test harnesses aligned |

### 2.3 Browser Extension & Native Messaging

| Surface | Current MDM Identifier | Planned TDM Target | Notes |
|---|---|---|---|
| Native host name & manifests | `com.misterdownloadmanager.host` (`crates/ipc/src/browsers.rs`) | `com.tiyadownloadmanager.host` (`com.tiyadownloadmanager.host.json`, `.firefox.json`) | Update `crates/nmhost`, `extension/background.js`, `tdm.iss` `[UninstallDelete]` |
| Chromium unpacked key & ID | `extension/manifest.json` `"key"`, `UNPACKED_ID = "oogbclbbninliongijffeeggalppliok"` | Generate new RSA keypair for TDM extension, derive new 32-char `UNPACKED_ID` in `crates/ipc/src/extension.rs` | Verified by `tools/extension/check-pack.mjs` |
| Store extension IDs | `STORE_ID = "ejoleppdfgjdndddcjoehopknmlglojp"` (MDM's CWS ID), `FIREFOX_ID = "integration@misterdownloadmanager.com"` | TDM's own CWS/Edge/Opera IDs (gated via `valid_id()` until published), `integration@tiyadownloadmanager.com` (or TDM domain) | `valid_id()` cleanly skips pending store IDs until published |
| Extension UI & branding | `extension/_locales/en/messages.json` (157 hits across 52 locales), `extension/video.js` inline base64 `LOGO`, `extension/popup.js` | Replace strings with Tiya Download Manager / TDM, replace `LOGO` base64 with new `icon-48.png`, update homepage/help/support URLs | Run `tools/extension/locales.py`, `pack.ps1`, `check-pack.mjs`, `test.mjs` |
| Extension zip/xpi filenames | `mdm-chromium.zip`, `mdm-firefox.xpi`, `mdm-chrome-store.zip` | `tdm-chromium.zip`, `tdm-firefox.xpi`, `tdm-chrome-store.zip` | Update `pack.ps1`, `tdm.iss`, `build.ps1` |

### 2.4 Network Identity, Updater & Companion Servers

| Surface | Current MDM Value | Planned TDM Target | Notes |
|---|---|---|---|
| HTTP User-Agent | `MisterDownloadManager/<ver>` (`engine/agent.rs`, `tools/lib.rs`, `debrid/lib.rs`, `crashui.rs`, `torrent/lib.rs`) | `TiyaDownloadManager/<ver>` | Update `tools/relay.rs` Basic realm `"TDM"` & `gallery.rs` URL |
| Website & Help URLs | `https://misterdownloadmanager.com` (`help.rs`, `cli`, `mcp`, `ipc/api.rs`, `extension`) | TDM website/docs domain (or GitHub Pages URL until custom domain is live) | Ensure `help.rs` links resolve to valid TDM help or fallback |
| GitHub Repo & Updater | `anefzaoui/misterdownloadmanager` (`help.rs`, `tools/github.rs`, `tools/update.rs`, `tools/ffmpeg.rs`, `crash/github.rs`) | Target TDM GitHub repository (`<owner>/<repo>`), asset prefix `TiyaDownloadManager-<ver>-*`, new `ffmpeg-builds.txt` URL | Generate new TDM OpenPGP release signing key (`crates/tools/keys/tdm-release.asc`) to replace `MDM_KEY`; **keep** upstream `yt-dlp.asc`, `gallery-dl.asc`, `node/*.asc` |
| Remote Web UI | `crates/remote/web/manifest.webmanifest`, `tls.rs` (`"Mister Download Manager"`), `app.js` (`'mdm-token'`) | `"Tiya Download Manager"` / `"TDM"`, TLS cert CN `"Tiya Download Manager"`, `'tdm-token'` | Keeps LAN pairing cleanly separated |
| GeoIP binary header | `crates/geo/src/lib.rs` (`b"MDMGEO\x01"`) | Keep `b"MDMGEO\x01"` or update both `tools/geo/build.py` and `crates/geo/src/lib.rs` together | Binary format contract |

### 2.5 Visual Assets, Installer & Localization

| Surface | Current MDM Asset / File | Planned TDM Target | Notes |
|---|---|---|---|
| App Icon | `art/Mister Download Manager.png`, `crates/app/assets/icons/app/mdm*.png`, `mdm.ico`, `extension/icons/icon-*.png` | New TDM source PNG -> run `tools/icon/build_icon.py` to regenerate all 8 PNG sizes, multi-size `tdm.ico`, and 4 extension PNGs | Preserves crisp <32 px tight-crop + >=48 px full-crop rendering |
| Installer Script & Output | `tools/installer/mdm.iss` (`AppId={{667DB4D8-...}}`), `MisterDownloadManager-<ver>-setup.exe` / `-portable.zip` / `-x64.zip` | `tools/installer/tdm.iss` with a **new unique GUID `AppId`**, `TiyaDownloadManager-<ver>-setup.exe`, `-portable.zip`, `-${Arch}.zip` | Prevents Inno Setup from overwriting an existing MDM install on users' machines |
| App Localization (`i18n/`) | `i18n/en.tsv` (475 hits) + 86 `.tsv` files + `i18n/terms/` + `i18n/style/` | Replace brand strings (`Mister Download Manager` -> `Tiya Download Manager`, `MDM` -> `TDM`) across `en.tsv` and update translation catalogs without breaking placeholders (`{}`, `&`, `\n`) or human-reviewed rows | Run `tools/i18n/extract.py` and `reviewed_guard.py` |
| Installer Languages | `tools/installer/languages/*.isl` (344 hits) | Update brand strings in `languages.py` and regenerate/update `.isl` catalogs | Keep `%1`, `%n`, `[name]` Inno placeholders intact |
| About Dialog & Attribution | `crates/app/src/help.rs:898-1025`, `ATTRIBUTION.md` | Add TDM project info/copyright while preserving `GPL-3.0-or-later`, Ahmed Nefzaoui / Mister Download Manager upstream credit, Pavan Kalyan Neerukonda, and `ATTRIBUTION.md` links | Mandatory for GPL-3.0 + clean attribution |

---

## 3. Phased Rebranding Execution Plan

1. **Phase 1 — Provision & Baseline Build:** Install missing Windows build tools (`NASM`, `LLVM/libclang`, `Inno Setup 6.3`, `Python 3`, `Node 22`), verify unmodified `cargo build` and `cargo test` pass on this host as the baseline.
2. **Phase 2 — Visual Identity & Legal Foundation:** Create TDM app icon (`art/` + `tools/icon/build_icon.py`), update `LICENSE` notices / `ATTRIBUTION.md` / `CHANGELOG.md` modification log, and update `Cargo.toml` + `crates/app/build.rs` PE metadata.
3. **Phase 3 — Core App, Windows OS & Network Identity:** Update executable names (`tiyadownloadmanager*`), `APP_ID`, `MAIN_TITLE`, mutex, `%APPDATA%\tiyadownloadmanager`, Registry keys/ProgIDs, Credential Manager `SERVICE`, User-Agents, `tdm-remote` web manifest/TLS CN, and `tdm-mcp` server name; keep `.mdm.*` legacy resume compatibility if desired.
4. **Phase 4 — Extension, Native Host & Updater Infrastructure:** Update `com.tiyadownloadmanager.host`, generate TDM extension keypair + `UNPACKED_ID`, update `extension/` manifests/scripts/`video.js` icon, configure TDM GitHub repo + OpenPGP release key (`tdm-release.asc`) + `ffmpeg-builds.txt` hosting, and verify `tools/extension/test.mjs` and `e2e.mjs`.
5. **Phase 5 — Installer & Localization:** Update `tools/installer/tdm.iss` (new `AppId` GUID, updated `build.ps1`, fixed `.Torrent` ProgID casing), systematically update `i18n/*.tsv`, `extension/_locales/*/messages.json`, and `tools/installer/languages/*.isl`, then run full release packaging + `smoke.py` + Windows UI/tray/installer verification.

---

## 4. Risks & Verification Gates

- **Do not break `tools/extension/check-pack.mjs`:** Changing `extension/manifest.json`'s `"key"` requires updating `UNPACKED_ID` in `crates/ipc/src/extension.rs` to the exact SHA-256 `a..p` extension ID.
- **Do not break `crates/app/build.rs` or `.cargo/config.toml`:** Removing `+crt-static`, `/SUBSYSTEM:WINDOWS,5.02`, or `/DELAYLOAD:opengl32.dll` will regress Windows startup compatibility, dialog frame sizing, and Mesa software GL loading.
- **Do not break i18n text fit:** `"Tiya Download Manager"` is 21 characters vs. `"Mister Download Manager"` (23 characters) — slightly shorter, reducing overflow risk, though `MDM_FIT_AUDIT` should still be run on key dialogs.
- **Dual-install coexistence:** Using a distinct `AppId` GUID, mutex name, registry subtree, `%APPDATA%` folder, and native host name (`com.tiyadownloadmanager.host`) guarantees TDM can coexist cleanly alongside an existing MDM installation without registry or mutex collisions.
