# Tiya Download Manager (TDM) 1.0.5 — Windows x64 & ARM64 Release Notes

Tiya Download Manager (TDM) is a free, open-source Windows 10 and Windows 11 download manager built in Rust by **Rituraj** ([https://github.com/jcksprwx/Tiya-Download-Manager](https://github.com/jcksprwx/Tiya-Download-Manager)), derived from **Mister Download Manager** (GPL-3.0-or-later).

---

## 1. System Requirements
- **Operating System:** Windows 10 (64-bit) or Windows 11 (64-bit)
- **Architecture:** `x86_64` (Windows x64)
- **Runtime Dependencies:** Static MSVC C runtime (`+crt-static`) is linked directly into the release executables (no separate Visual C++ Redistributable download required).
- **Optional Helper Tools:** `yt-dlp` (with `node`/`deno`/`qjs`), `ffmpeg`/`ffprobe`, `gallery-dl`, and `7z.exe`/`NanaZipC.exe` for video/gallery extraction and RAR/7z archives (configured or downloaded in **Helpers...**).

---

## 2. Windows x64 Release Outputs (`target\dist\`)

| File | Description |
|---|---|
| `TiyaDownloadManager.exe` | Standalone main TDM binary (inside the x64 zip, portable zip, installer, and `target\x86_64-pc-windows-msvc\release\`) |
| `TiyaDownloadManager-1.0.1-setup.exe` | Inno Setup 6 Windows x64 installer (per-user or all-users) |
| `TiyaDownloadManager-1.0.1-portable.zip` | Portable distribution with a pre-created `data\` folder (zero registry writes) |
| `TiyaDownloadManager-1.0.1-x64.zip` | Standard zip archive (uses `%APPDATA%\tiyadownloadmanager`) |
| `TiyaDownloadManager-1.0.1-source.zip` | Complete GPL-3.0 Corresponding Source archive |
| `SHA256SUMS.txt` | Lowercase SHA-256 checksums for all release artifacts |

Companion binaries bundled alongside `TiyaDownloadManager.exe`:
- `TiyaDownloadManager-cli.exe` — command-line launcher
- `TiyaDownloadManager-nmhost.exe` — browser native messaging host
- `TiyaDownloadManager-mcp.exe` — local MCP stdio server

---

## 3. Installer & Portable Behavior

- **Custom Icon & Windows Metadata:** Embedded `tdm.ico` and Windows `VERSIONINFO` (`ProductName`, `FileDescription`, `CompanyName`, `LegalCopyright`, AppUserModelID `com.tiya.downloadmanager`).
- **Install Scope:** Supports per-user (`%LOCALAPPDATA%\Programs\Tiya Download Manager`, no UAC required) or machine-wide (`Program Files\Tiya Download Manager`) installation.
- **Shortcuts & Associations:**
  - Start Menu shortcut (`Tiya Download Manager`).
  - Optional Desktop shortcut (unchecked by default).
  - Optional Chrome, Edge, Brave, Opera, Vivaldi, and Firefox native messaging host registration (`TiyaDownloadManager-nmhost.exe --register` / `--unregister`).
  - Optional `.torrent` file and `magnet:` URI associations + Windows Default Apps Capabilities registration.
  - Optional Windows startup launch (`/startup`).
- **Upgrades & Restarts:** Running `TiyaDownloadManager.exe` cleanly closes via `/exit` (`TiyaDownloadManager.Running` mutex) before replacing binaries during in-place upgrades or uninstalls. Silent `/updated` relaunch restores the running session after updates.
- **Clean Uninstallation & Data Preservation:** Uninstalling unregisters native messaging hosts and removes TDM's `.torrent`/`magnet` classes only if they still point to TDM. **User downloaded files are never deleted.** User configuration and download history (`%APPDATA%\tiyadownloadmanager`) are **preserved by default** and removed only when explicitly confirmed in interactive uninstall (`KeepData` prompt).
- **Portable Execution:** Extracting `TiyaDownloadManager-1.0.1-portable.zip` keeps settings, download state, and credentials strictly inside the local `data\` folder without writing to Windows Registry or Start Menu.

---

## 4. Build & Feature Notes

- **Build Verification Mode (`--no-default-features` vs Full CI Release):**
  - If the host machine does not have `NASM` installed for BoringSSL compilation (`wreq` / `browser-connection` feature), local builds use `.\tools\installer\build.ps1 -NoDefaultFeatures` (omitting BoringSSL browser-like TLS impersonation fallback while retaining Rustls HTTP/HTTPS/FTP/BitTorrent, multi-connection segmentation, native messaging, CLI, MCP, remote control, and archive tools).
  - Full CI/production releases with `NASM` + `LLVM` installed omit `-NoDefaultFeatures` so `browser-connection` is included.
- **Unsigned Local Build:** Unless `$env:MDM_SIGN_COMMAND` is configured with a valid Authenticode certificate, local installer and binary builds are unsigned.

---

## 5. GPL-3.0 Compliance & Licensing

- **License:** GNU General Public License v3.0 or later (`GPL-3.0-or-later`), see `LICENSE.txt`.
- **Attribution & Third-Party Notices:** See `ATTRIBUTION.txt` and `GPL3_SOURCE_OFFER.txt`.
- **Corresponding Source:** The complete source tree for this build is packaged alongside the release binaries in `TiyaDownloadManager-1.0.1-source.zip`.
