<div align="center">

<img src="art/Tiya%20Download%20Manager.png" alt="Tiya Download Manager logo" width="140">

# Tiya Download Manager (TDM)

**A fast, free, open-source download manager for Windows, Linux, and macOS.**  
*Multi-connection acceleration, crash-safe resume, torrents, web video capture, browser integration, and 87 languages — with zero ads, trials, or sign-ups.*

<p>
  <a href="https://tdm.pages.dev"><img src="https://img.shields.io/badge/Website-tdm.pages.dev-1f63d6?style=for-the-badge&logo=cloudflarepages&logoColor=white" alt="Website"></a>
  <a href="https://github.com/jcksprwx/Tiya-Download-Manager/releases/latest"><img src="https://img.shields.io/badge/Download-Latest%20Release-16a34a?style=for-the-badge&logo=github&logoColor=white" alt="Download Latest Release"></a>
  <a href="docs/README.md"><img src="https://img.shields.io/badge/Docs-User%20Guide-475569?style=for-the-badge&logo=readthedocs&logoColor=white" alt="Documentation"></a>
</p>

<p>
  <a href="https://github.com/jcksprwx/Tiya-Download-Manager/releases/latest"><img src="https://img.shields.io/github/v/release/jcksprwx/Tiya-Download-Manager?style=flat-square&logo=github&color=2a78d6" alt="Latest release"></a>
  <a href="https://github.com/jcksprwx/Tiya-Download-Manager/releases"><img src="https://img.shields.io/github/downloads/jcksprwx/Tiya-Download-Manager/total?style=flat-square&logo=github&color=16a34a" alt="Total downloads"></a>
  <a href="https://github.com/jcksprwx/Tiya-Download-Manager/actions/workflows/release.yml"><img src="https://img.shields.io/github/actions/workflow/status/jcksprwx/Tiya-Download-Manager/release.yml?style=flat-square&logo=github&label=release%20build" alt="Release build"></a>
  <a href="https://github.com/jcksprwx/Tiya-Download-Manager/stargazers"><img src="https://img.shields.io/github/stars/jcksprwx/Tiya-Download-Manager?style=flat-square&logo=github&color=eab308" alt="GitHub stars"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/jcksprwx/Tiya-Download-Manager?style=flat-square&color=64748b" alt="GPL-3.0 license"></a>
</p>

<p>
  <sub>Maintained by <b>Rituraj</b> · Derived from <a href="https://github.com/anefzaoui/misterdownloadmanager">Mister Download Manager</a> (GPL-3.0-or-later)</sub>
</p>

<br>

<img src="website/assets/screens/main-tdm.png" alt="Tiya Download Manager main window" width="880">

</div>

---

<table align="center">
  <tr>
    <td align="center" width="210">
      <img src="docs/images/icons/faster.png" width="68" alt=""><br>
      <h3>5× Faster</h3>
      <sub>1 GB file in 1 s vs 5.5 s on a local test server</sub>
    </td>
    <td align="center" width="210">
      <img src="docs/images/icons/languages.png" width="68" alt=""><br>
      <h3>87 Languages</h3>
      <sub>Full RTL support &amp; machine + native translations</sub>
    </td>
    <td align="center" width="210">
      <img src="docs/images/icons/free.png" width="68" alt=""><br>
      <h3>100% Free</h3>
      <sub>GPL-3.0 open source — no trial, no ads, ever</sub>
    </td>
    <td align="center" width="210">
      <img src="docs/images/icons/torrent.png" width="68" alt=""><br>
      <h3>Torrents &amp; Video</h3>
      <sub>Magnet links, .torrent files, yt-dlp &amp; gallery-dl</sub>
    </td>
  </tr>
</table>

<p align="center">
  <a href="#download"><b>Download</b></a> ·
  <a href="#why-tiya-download-manager"><b>Why TDM?</b></a> ·
  <a href="#screenshots"><b>Screenshots</b></a> ·
  <a href="#features"><b>Features</b></a> ·
  <a href="#for-developers"><b>Build from Source</b></a> ·
  <a href="docs/getting-started.md"><b>Getting Started</b></a>
</p>

---

## Why Tiya Download Manager?

**Familiar desktop workflow. Modern Rust engine underneath. Zero cost.**

<p align="center">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="docs/images/races-dark.svg">
    <img src="docs/images/races-light.svg" alt="Benchmark comparison: Tiya Download Manager vs IDM" width="860">
  </picture>
</p>

<!-- compare:start -->
| Feature | Tiya Download Manager | IDM 6.42 |
| --- | --- | --- |
| Download a big file (1 GB) | **1 second** | 5.5 seconds |
| Download a small file | **Instantly** | 3.1 seconds |
| Download over a shaky connection | **1.6 seconds** | 5.4 seconds |
| Wait before a download starts | **Instantly** | 3.1 seconds |
| Price | **Free, forever** | Paid (30-day trial) |
| Ads, nag screens, sign-up | **None** | Registration required |
| Cross-platform | **Windows, Linux, macOS** | Windows only |
| Open source | **Yes (GPL-3.0)** | No |
<!-- compare:end -->

> Measured on the same computer against a local loopback test server at default settings ([methodology](#benchmark-methodology)).

---

## Download

Grab the latest installers and packages from **[GitHub Releases](https://github.com/jcksprwx/Tiya-Download-Manager/releases/latest)** or **[tdm.pages.dev](https://tdm.pages.dev)**.

### Windows (10 & 11 — x64, ARM64)
| Package | Description |
| --- | --- |
| **`TiyaDownloadManager-*-setup.exe`** | **Recommended.** Full Windows installer with browser integration & language setup. |
| `TiyaDownloadManager-*-portable.zip` | Portable build — unzip and run anywhere, settings stay in the folder. |
| `TiyaDownloadManager-*-x64.zip` | Standalone binaries without installer. |
| `TiyaDownloadManager-*-*-arm64.*` | Native builds for **Windows on ARM** (Snapdragon & ARM64 PCs). |

> [!NOTE]
> On Windows, SmartScreen may show *"Windows protected your PC"* because releases are currently unsigned. Click **More info → Run anyway** to proceed.

### Linux (x86_64 & ARM64)
| Package | Distros / Usage |
| --- | --- |
| `TiyaDownloadManager-*-linux-*.deb` | Ubuntu, Debian, Mint, Pop!_OS (`sudo apt install ./<file>.deb`) |
| `TiyaDownloadManager-*-linux-*.rpm` | Fedora, openSUSE, RHEL (`sudo dnf install ./<file>.rpm`) |
| `TiyaDownloadManager-*-linux-*.AppImage` | Any Linux distro (`chmod +x` and run) |
| `TiyaDownloadManager-*-linux-*.tar.gz` | Plain binaries + browser extension |

### macOS (Apple Silicon & Intel)
| Package | Architecture |
| --- | --- |
| `TiyaDownloadManager-*-macos-arm64-experimental.dmg` | Apple Silicon (M1+) |
| `TiyaDownloadManager-*-macos-x86_64-experimental.dmg` | Intel Macs |

### Browser Extension & Android
- **Chromium (Chrome, Edge, Brave, Opera, Vivaldi):** Included in the Windows installer, or download `tdm-chromium.zip` from Releases and load unpacked ([setup guide](docs/browser-integration.md)).
- **Firefox:** Download `tdm-firefox.xpi` from Releases or install via [browser integration guide](docs/browser-integration.md).
- **Android (source preview):** See [android/README.md](android/README.md).

---

## Screenshots

<table>
  <tr>
    <td width="50%"><img src="docs/images/video-button-youtube.webp" alt="Download video button on YouTube"><br><sub><b>One click on YouTube</b>: floating Download video button over players.</sub></td>
    <td width="50%"><img src="docs/images/video-button-page.webp" alt="Download video button on any page"><br><sub><b>Any video on any page</b>: draggable button that remembers its spot.</sub></td>
  </tr>
  <tr>
    <td width="50%"><img src="docs/images/progress.webp" alt="Progress window"><br><sub><b>Live multi-connection progress</b>: per-segment bars, speed, and ETA.</sub></td>
    <td width="50%"><img src="docs/images/main-dark.webp" alt="Dark mode"><br><sub><b>Native Dark &amp; Light themes</b>: follows your OS automatically.</sub></td>
  </tr>
  <tr>
    <td><img src="docs/images/add-url.webp" alt="Add URL"><br><sub><b>Add URL &amp; Link Grabber</b>: batch links, FTP/HTTP index trees, and digests.</sub></td>
    <td><img src="docs/images/add-torrent.webp" alt="Add torrent"><br><sub><b>Built-in BitTorrent</b>: selective file picking, magnet links, and seeding limits.</sub></td>
  </tr>
  <tr>
    <td><img src="docs/images/progress-torrent.webp" alt="Torrent progress"><br><sub><b>Torrent inspector</b>: files, peers, trackers, and piece map.</sub></td>
    <td><img src="docs/images/progress-video.webp" alt="Video download progress"><br><sub><b>Video &amp; gallery downloads</b>: powered by yt-dlp and gallery-dl.</sub></td>
  </tr>
  <tr>
    <td><img src="docs/images/language-picker.webp" alt="Language picker"><br><sub><b>87 languages</b>: pick your language on first launch.</sub></td>
    <td><img src="docs/images/arabic-main.webp" alt="Arabic RTL interface"><br><sub><b>Full RTL layout</b>: Arabic, Hebrew, Persian, Urdu, and Uyghur.</sub></td>
  </tr>
  <tr>
    <td><img src="docs/images/scheduler.webp" alt="Scheduler"><br><sub><b>Overnight scheduler</b>: queued downloads, wake timers, and auto-shutdown.</sub></td>
    <td><img src="docs/images/options-connection.webp" alt="Options"><br><sub><b>Per-site rules &amp; proxies</b>: custom headers, proxies, and connection limits.</sub></td>
  </tr>
</table>

---

## Features

### Engine & Reliability
- **Dynamic Multi-Connection Segmentation:** Splits files into parallel HTTP/HTTPS streams and dynamically rebalances segments until the last byte.
- **Crash-Safe `.tdm.part` / `.tdm.json` Resume:** Atomic state persistence with automatic migration from legacy `.mdm.*` / `.idmnext.*` partial files.
- **Per-Site Rules & Security:** Custom `User-Agent`, headers, connection counts, per-site proxies, VPN interface binding with kill-switch, and encrypted DNS.
- **Checksum Verification:** Automatic MD5/SHA-256 verification against published digests (e.g. GitHub Releases & Hugging Face).

### Browser, Video & Torrents
- **Browser Integration:** Captures downloads from Chrome, Edge, Firefox, Brave, Opera, Vivaldi, and more, plus **Download all images/links** on any page.
- **Video & Gallery Capture:** One-click quality picker (4K/60fps, audio-only with cover art, multi-language audio tracks, subtitles) via `yt-dlp` and `gallery-dl`.
- **Full BitTorrent Client:** Magnet links, `.torrent` files, RSS feeds, sequential downloading, custom trackers, and ratio/seed limits.
- **Smart Link Grabber:** Unwraps `thunder://`, `flashget://`, `qqdl://`, Click'n'Load, FTP/HTTP index directories, and previews remote `.zip` contents before downloading.

### Automation, AI & Customization
- **CLI & Headless Server:** Full command-line interface (`TiyaDownloadManager-cli`), local HTTP API, and Docker/NAS headless mode ([docs/server.md](docs/server.md)).
- **MCP Server for AI Assistants:** Built-in `TiyaDownloadManager-mcp` lets Claude, Cursor, and VS Code manage downloads directly ([docs/ai-assistants.md](docs/ai-assistants.md)).
- **Themes & Accessibility:** 10 built-in themes (Classic, Native, High Contrast, Metro, Adwaita, Breeze, Luna, Aero, Aqua, Tiya) + custom theme files, UI scaling up to 200%, full keyboard navigation, and screen reader support.

---

## Benchmark Methodology

<details>
<summary><b>Click to expand local benchmark details (TDM vs IDM 6.42)</b></summary>

Both programs downloaded identical files from the local test server ([`crates/labserver`](crates/labserver)) across seven scenarios at default settings (median of alternating runs on the same machine):
- **Large file (1 GB):** TDM `1.0 s` vs IDM `5.5 s`
- **Small file:** TDM `instant` vs IDM `3.1 s`
- **Shaky connection:** TDM `1.6 s` vs IDM `5.4 s`

</details>

---

## For Developers

### Build from Source
Prerequisites: [Rust](https://rustup.rs/) (latest stable), plus platform dependencies:
- **Windows:** Visual Studio Build Tools (MSVC), NASM (for `btls-sys`), and Inno Setup 6 (optional, for installer).
- **Linux (Ubuntu/Debian):**
  ```bash
  sudo apt-get install -y libgtk-3-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev \
    libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev cmake libclang-dev
  ```
- **macOS:** Xcode Command Line Tools (`xcode-select --install`).

```bash
# Clone and run tests
git clone https://github.com/jcksprwx/Tiya-Download-Manager.git
cd Tiya-Download-Manager
cargo test --workspace -- --skip a_native_crash

# Build release binaries
cargo build --release -p tdm-app -p tdm-nmhost -p tdm-cli -p tdm-mcp
```

See [TDM_BUILD_GUIDE.md](TDM_BUILD_GUIDE.md) and [TDM_ARCHITECTURE.md](TDM_ARCHITECTURE.md) for workspace structure and packaging scripts.

---

## Contributing & Community

Bug reports and feature ideas are welcome in [Issues](https://github.com/jcksprwx/Tiya-Download-Manager/issues/new/choose) (or via **Help → Report a problem** inside the app).  
See [CONTRIBUTING.md](CONTRIBUTING.md), [GOVERNANCE.md](GOVERNANCE.md), and [CODE_OF_CONDUCT.md](CODE_OF_CONDUCT.md) before opening a pull request.

<details>
<summary><b>Contributors &amp; Star History</b></summary>

<!-- contributors:start (python tools/contributors.py readme) -->
<p>
<a href="https://github.com/AzureKnigh7" title="AzureKnigh7"><img src="art/contributors/azureknigh7.png" width="42" height="42" alt="AzureKnigh7"></a>
<a href="https://github.com/specailm5" title="specailm5"><img src="art/contributors/specailm5.png" width="42" height="42" alt="specailm5"></a>
<a href="https://github.com/osunday" title="osunday"><img src="art/contributors/osunday.png" width="42" height="42" alt="osunday"></a>
<a href="https://github.com/SwiftyPop" title="SwiftyPop"><img src="art/contributors/swiftypop.png" width="42" height="42" alt="SwiftyPop"></a>
<a href="https://github.com/mfat" title="mfat"><img src="art/contributors/mfat.png" width="42" height="42" alt="mfat"></a>
<a href="https://github.com/praveenkumar2K06" title="praveenkumar2K06"><img src="art/contributors/praveenkumar2k06.png" width="42" height="42" alt="praveenkumar2K06"></a>
<a href="https://github.com/shreeramncity" title="shreeramncity"><img src="art/contributors/shreeramncity.png" width="42" height="42" alt="shreeramncity"></a>
<a href="https://github.com/AwesomeIronman" title="AwesomeIronman"><img src="art/contributors/awesomeironman.png" width="42" height="42" alt="AwesomeIronman"></a>
<a href="https://github.com/Maldo-0750" title="Maldo-0750"><img src="art/contributors/maldo-0750.png" width="42" height="42" alt="Maldo-0750"></a>
<a href="https://github.com/Twig6943" title="Twig6943"><img src="art/contributors/twig6943.png" width="42" height="42" alt="Twig6943"></a>
<a href="https://github.com/ADIxxDEV" title="ADIxxDEV"><img src="art/contributors/adixxdev.png" width="42" height="42" alt="ADIxxDEV"></a>
<a href="https://github.com/crse" title="crse"><img src="art/contributors/crse.png" width="42" height="42" alt="crse"></a>
<a href="https://github.com/dhrubo11" title="dhrubo11"><img src="art/contributors/dhrubo11.png" width="42" height="42" alt="dhrubo11"></a>
<a href="https://github.com/Drigva" title="Drigva"><img src="art/contributors/drigva.png" width="42" height="42" alt="Drigva"></a>
<a href="https://github.com/EnderDobra" title="EnderDobra"><img src="art/contributors/enderdobra.png" width="42" height="42" alt="EnderDobra"></a>
<a href="https://github.com/farjanatech" title="farjanatech"><img src="art/contributors/farjanatech.png" width="42" height="42" alt="farjanatech"></a>
<a href="https://github.com/gowzee" title="gowzee"><img src="art/contributors/gowzee.png" width="42" height="42" alt="gowzee"></a>
<a href="https://github.com/husnainahmedrana" title="husnainahmedrana"><img src="art/contributors/husnainahmedrana.png" width="42" height="42" alt="husnainahmedrana"></a>
<a href="https://github.com/justnxhom" title="justnxhom"><img src="art/contributors/justnxhom.png" width="42" height="42" alt="justnxhom"></a>
<a href="https://github.com/mayankmohan1992" title="mayankmohan1992"><img src="art/contributors/mayankmohan1992.png" width="42" height="42" alt="mayankmohan1992"></a>
<a href="https://github.com/Mpsp4321" title="Mpsp4321"><img src="art/contributors/mpsp4321.png" width="42" height="42" alt="Mpsp4321"></a>
<a href="https://github.com/sadatdaniel" title="sadatdaniel"><img src="art/contributors/sadatdaniel.png" width="42" height="42" alt="sadatdaniel"></a>
<a href="https://github.com/SHURmanizer" title="SHURmanizer"><img src="art/contributors/shurmanizer.png" width="42" height="42" alt="SHURmanizer"></a>
<a href="https://github.com/Uyaii" title="Uyaii"><img src="art/contributors/uyaii.png" width="42" height="42" alt="Uyaii"></a>
<a href="https://github.com/Volcanify" title="Volcanify"><img src="art/contributors/volcanify.png" width="42" height="42" alt="Volcanify"></a>
<a href="https://github.com/Zekidt" title="Zekidt"><img src="art/contributors/zekidt.png" width="42" height="42" alt="Zekidt"></a>
<a href="https://github.com/Stark-0505" title="Stark-0505"><img src="art/contributors/stark-0505.png" width="42" height="42" alt="Stark-0505"></a>
<a href="https://github.com/dr-strange15" title="dr-strange15"><img src="art/contributors/dr-strange15.png" width="42" height="42" alt="dr-strange15"></a>
</p>
<!-- contributors:end -->

<a href="https://star-history.com/#jcksprwx/Tiya-Download-Manager&Date">
  <picture>
    <source media="(prefers-color-scheme: dark)" srcset="https://api.star-history.com/svg?repos=jcksprwx/Tiya-Download-Manager&type=Date&theme=dark">
    <img src="https://api.star-history.com/svg?repos=jcksprwx/Tiya-Download-Manager&type=Date" alt="Tiya Download Manager's GitHub stars over time" width="600">
  </picture>
</a>

</details>

---

## Licence & Attribution

Tiya Download Manager is free software under the **[GNU General Public License v3.0 or later](LICENSE)**.  
Derived from [Mister Download Manager](https://github.com/anefzaoui/misterdownloadmanager) (Copyright © 2026 Ahmed Nefzaoui), maintained and customized by **Rituraj** (`jcksprwx`).

Built with [egui](https://github.com/emilk/egui), [librqbit](https://github.com/ikatson/rqbit), [zip](https://github.com/zip-rs/zip2), [yt-dlp](https://github.com/yt-dlp/yt-dlp), and [flag-icons](https://github.com/lipis/flag-icons). See [ATTRIBUTION.md](ATTRIBUTION.md) for full third-party credits.
