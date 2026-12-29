<div align="center">

<img src="art/Tiya%20Download%20Manager.png" alt="Tiya Download Manager logo" width="136">

# Tiya Download Manager (TDM)

**Fast, free, open-source download manager for Windows, Linux, and macOS.**  
*Multi-connection acceleration · Crash-safe resume · Customizable toolbar · BitTorrent · Web video & playlist capture · Download statistics · Mini mode — zero ads, trials, or sign-ups.*

<p>
  <a href="https://tdm.pages.dev"><img src="https://img.shields.io/badge/Website-tdm.pages.dev-1f63d6?style=for-the-badge&logo=cloudflarepages&logoColor=white" alt="Website"></a>
  <a href="https://github.com/jcksprwx/Tiya-Download-Manager/releases/latest"><img src="https://img.shields.io/badge/Download-Stable%20Release-16a34a?style=for-the-badge&logo=github&logoColor=white" alt="Download Stable Release"></a>
  <a href="https://github.com/jcksprwx/Tiya-Download-Manager/releases"><img src="https://img.shields.io/badge/Beta-Pre--Releases-d97706?style=for-the-badge&logo=github&logoColor=white" alt="Beta Pre-Releases"></a>
  <a href="docs/README.md"><img src="https://img.shields.io/badge/Docs-User%20Guide-475569?style=for-the-badge&logo=readthedocs&logoColor=white" alt="User Guide"></a>
</p>

<p>
  <a href="https://github.com/jcksprwx/Tiya-Download-Manager/releases/latest"><img src="https://img.shields.io/github/v/release/jcksprwx/Tiya-Download-Manager?style=flat-square&logo=github&color=2a78d6" alt="Latest release"></a>
  <a href="https://github.com/jcksprwx/Tiya-Download-Manager/releases"><img src="https://img.shields.io/github/v/release/jcksprwx/Tiya-Download-Manager?include_prereleases&style=flat-square&logo=github&label=beta&color=d97706" alt="Latest beta"></a>
  <a href="https://github.com/jcksprwx/Tiya-Download-Manager/releases"><img src="https://img.shields.io/github/downloads/jcksprwx/Tiya-Download-Manager/total?style=flat-square&logo=github&color=16a34a" alt="Total downloads"></a>
  <a href="https://github.com/jcksprwx/Tiya-Download-Manager/actions/workflows/release.yml"><img src="https://img.shields.io/github/actions/workflow/status/jcksprwx/Tiya-Download-Manager/release.yml?style=flat-square&logo=github&label=build" alt="Release build"></a>
  <a href="https://github.com/jcksprwx/Tiya-Download-Manager/stargazers"><img src="https://img.shields.io/github/stars/jcksprwx/Tiya-Download-Manager?style=flat-square&logo=github&color=eab308" alt="GitHub stars"></a>
  <a href="LICENSE"><img src="https://img.shields.io/github/license/jcksprwx/Tiya-Download-Manager?style=flat-square&color=64748b" alt="GPL-3.0 license"></a>
</p>

<p>
  <sub>Maintained by <b>Rituraj</b> (<code>jcksprwx</code>) · Derived from <a href="https://github.com/anefzaoui/misterdownloadmanager">Mister Download Manager</a> (GPL-3.0-or-later)</sub>
</p>

<br>

<img src="website/assets/screens/main-tdm.png" alt="Tiya Download Manager main window" width="880">

</div>

<p align="center">
  <a href="#highlights"><b>Highlights</b></a> ·
  <a href="#download"><b>Download</b></a> ·
  <a href="#why-tiya-download-manager"><b>Benchmarks</b></a> ·
  <a href="#features"><b>Features</b></a> ·
  <a href="#screenshots"><b>Screenshots</b></a> ·
  <a href="#for-developers"><b>Build from Source</b></a> ·
  <a href="docs/getting-started.md"><b>Getting Started</b></a>
</p>

---

## Highlights

<table align="center">
  <tr>
    <td align="center" width="215">
      <img src="docs/images/icons/faster.png" width="64" alt=""><br>
      <b>5× Faster Engine</b><br>
      <sub>Dynamic multi-connection splitting with live segment rebalancing</sub>
    </td>
    <td align="center" width="215">
      <img src="docs/images/icons/torrent.png" width="64" alt=""><br>
      <b>Video &amp; BitTorrent</b><br>
      <sub>4K/MKV/subtitles via yt-dlp, HLS/DASH preview &amp; full torrent client</sub>
    </td>
    <td align="center" width="215">
      <img src="docs/images/icons/languages.png" width="64" alt=""><br>
      <b>Customizable UI</b><br>
      <sub>Custom toolbar layout, 10 themes (Classic default), RTL support &amp; UI scaling</sub>
    </td>
    <td align="center" width="215">
      <img src="docs/images/icons/free.png" width="64" alt=""><br>
      <b>100% Free &amp; Open</b><br>
      <sub>GPL-3.0, Stable &amp; Beta channels, SHA-256 verified auto-updater</sub>
    </td>
  </tr>
</table>

---

## Download

Get the latest **Stable** or **Beta** builds from **[GitHub Releases](https://github.com/jcksprwx/Tiya-Download-Manager/releases)** or **[tdm.pages.dev](https://tdm.pages.dev)** — or switch between **Stable** and **Beta** channels anytime inside the app.

### Windows (10 & 11 — x64, ARM64)
| Package | Description |
| --- | --- |
| **`TiyaDownloadManager-*-setup.exe`** | **Recommended.** Full Windows installer (`\TiyaApps\`, browser integration, Start Menu, auto-updates). |
| `TiyaDownloadManager-*-portable.zip` | Portable edition — unzip and run anywhere; settings stay in the `data` folder. |
| `TiyaDownloadManager-*-x64.zip` | Standalone binaries without installer. |
| `TiyaDownloadManager-*-*-arm64.*` | Native builds for **Windows on ARM** (Snapdragon & ARM64 PCs). |

> [!NOTE]
> Windows SmartScreen may show *"Windows protected your PC"* because releases are currently unsigned. Click **More info → Run anyway** to proceed.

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

### Browser Extension & Mobile
* **Chromium (Chrome, Edge, Brave, Opera, Vivaldi):** Included in the Windows installer, or load `tdm-chromium.zip` from Releases ([setup guide](docs/browser-integration.md)).
* **Firefox:** Install `tdm-firefox.xpi` from Releases ([setup guide](docs/browser-integration.md)).
* **Android (source preview):** See [android/README.md](android/README.md).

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

<details>
<summary><b>Benchmark methodology (local loopback test server)</b></summary>

Both programs downloaded identical files from the local test server ([`crates/labserver`](crates/labserver)) across seven scenarios at default settings (median of alternating runs on the same machine):
* **Large file (1 GB):** TDM `1.0 s` vs IDM `5.5 s`
* **Small file:** TDM `instant` vs IDM `3.1 s`
* **Shaky connection:** TDM `1.6 s` vs IDM `5.4 s`

</details>

---

## Features

<table>
  <tr>
    <td valign="top" width="50%">
      <h3>⚡ Download Engine &amp; Reliability</h3>
      <ul>
        <li><b>Multi-Connection Acceleration:</b> Splits files into parallel HTTP/HTTPS streams with live segment rebalancing and running connection counts.</li>
        <li><b>Crash-Safe Resume &amp; Backups:</b> Atomic <code>.tdm.part</code> / <code>.tdm.json</code> state, automatic generationed list backups, and portable unfinished download export/import.</li>
        <li><b>Mirrors, Stalled Takeover &amp; Link Renewal:</b> Multi-mirror segment downloading, automatic stalled-connection takeover, CDN byte-compare without ETags, and expiring link renewal (including <code>itch.io</code> &amp; long videos).</li>
        <li><b>Per-Site Rules &amp; Privacy:</b> Custom <code>User-Agent</code>, headers across stream pieces &amp; redirects, IDN domain rules (e.g. <code>bücher.de</code>), per-site proxies, VPN kill-switch binding, encrypted DNS, and MD5/SHA-256 verification.</li>
      </ul>
    </td>
    <td valign="top" width="50%">
      <h3>🎬 Video, Playlists &amp; Browser Extension</h3>
      <ul>
        <li><b>Video &amp; Gallery Capture:</b> 4K/60fps, <b>Save as MKV</b>, audio-only with cover art, multi-language audio tracks, direct Tumblr video downloads, and <b>Subtitles only</b> (with clear failure reasons) via <code>yt-dlp</code> &amp; <code>gallery-dl</code>.</li>
        <li><b>Streamed Video Preview &amp; Piece Safety:</b> Preview HLS &amp; DASH streams while downloading, plus automatic retry/skip when a server returns a picture or HTML page instead of media.</li>
        <li><b>Smart <code>yt-dlp</code> Recovery:</b> Checks picked <code>yt-dlp</code> versions, detects missing JS runtimes and outdated installs, and offers managed Node.js or TDM's own auto-updated <code>yt-dlp</code>.</li>
        <li><b>Browser Popup Controls:</b> Chrome, Edge, Firefox, Brave, Opera &amp; Vivaldi — multi-video page detection, WebM/FLAC/Opus capture, <b>Pause on this site</b>, web-component bypass key, and bulk page link/image capture.</li>
      </ul>
    </td>
  </tr>
  <tr>
    <td valign="top" width="50%">
      <h3>🌐 Full BitTorrent Client</h3>
      <ul>
        <li><b>Magnet, Info Hash, <code>.torrent</code> &amp; RSS:</b> Add from info hash alone or multi-network magnets, watched <code>.torrent</code> folder settings, <code>Magnet</code> Source column label, and optional magnet association switch.</li>
        <li><b>Protocol Encryption &amp; Web Seeds:</b> Encrypted peer connections (qBittorrent/libtorrent MSE compatible), HTTP/HTTPS web seeds, and auto-stop when enough seeds are sharing.</li>
        <li><b>In-Torrent Controls:</b> Search/filter files (text, globs, <code>/regex/</code>), per-file/folder priority, live file/folder rename, tracker editor, peer add/ban, and per-torrent share limits.</li>
      </ul>
    </td>
    <td valign="top" width="50%">
      <h3>📊 Productivity, Stats &amp; Customization</h3>
      <ul>
        <li><b>Customizable Toolbar &amp; Sharp UI:</b> Choose buttons, order, icon size, and label placement (<code>View → Toolbar → Customize...</code>) with a 12-button default layout (<code>Add URL</code>, <code>Add Torrent</code>, <code>Batch Download</code>, <code>Import</code>, <code>Resume</code>, <code>Stop</code>, <code>Delete</code>, <code>Stop All</code>, <code>Delete Completed</code>, <code>Scheduler</code>, <code>Options</code>, <code>Preview</code>) and crisp vector arrows/icons at every scale.</li>
        <li><b>Download Statistics &amp; Mini Mode:</b> <b>Summary</b> (daily bar chart, total data, avg speed), <b>Where from</b>, and <b>Reliability</b> tabs, plus a compact floating <b>Mini mode</b> window.</li>
        <li><b>Recycle Bin / Trash &amp; Smart List:</b> Sends deleted finished files safely to Recycle Bin / Trash, virtualized list for thousands of rows, incremental quit-mid-delete recovery, 19 columns, and <b>Delete Missing</b>.</li>
        <li><b>Link Grabber, Queues &amp; CLI/RPC:</b> Web-page file picking, magnet &amp; Batch download tabs, UTF-8 ZIP preview, 10 themes (<b>Classic</b> default), LTR/RTL direction, <code>TiyaDownloadManager-cli</code>, aria2 RPC, and <code>TiyaDownloadManager-mcp</code> (<a href="docs/ai-assistants.md">guide</a>).</li>
      </ul>
    </td>
  </tr>
</table>

---

## Screenshots

<p align="center">
  <img src="docs/images/main-dark.webp" alt="Tiya Download Manager dark mode" width="880"><br>
  <sub><b>Native Dark Mode</b> — follows your OS theme automatically, or choose from 10 built-in themes.</sub>
</p>

---

## For Developers

### Build from Source
Prerequisites: [Rust](https://rustup.rs/) (latest stable), plus platform dependencies:
* **Windows:** Visual Studio Build Tools (MSVC), NASM (for `btls-sys`), and Inno Setup 6 (optional, for installer).
* **Linux (Ubuntu/Debian):**
  ```bash
  sudo apt-get install -y libgtk-3-dev libxkbcommon-dev libwayland-dev libgl1-mesa-dev \
    libxcb-render0-dev libxcb-shape0-dev libxcb-xfixes0-dev cmake libclang-dev
  ```
* **macOS:** Xcode Command Line Tools (`xcode-select --install`).

```bash
# Clone and run tests
git clone https://github.com/jcksprwx/Tiya-Download-Manager.git
cd Tiya-Download-Manager
cargo test --workspace -- --skip a_native_crash

# Build release binaries
cargo build --release -p tdm-app -p tdm-nmhost -p tdm-cli -p tdm-mcp
```

See [TDM_BUILD_GUIDE.md](TDM_BUILD_GUIDE.md), [TDM_ARCHITECTURE.md](TDM_ARCHITECTURE.md), and [docs/server.md](docs/server.md) for workspace structure, packaging scripts, and headless server setup.

---

## Contributing & Community

Bug reports and feature ideas are welcome in [Issues](https://github.com/jcksprwx/Tiya-Download-Manager/issues/new/choose) (or via **Help → Report a problem** inside the app).  
See [GOVERNANCE.md](GOVERNANCE.md) for project governance and review details.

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
