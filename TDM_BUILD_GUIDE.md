# Tiya Download Manager (TDM) — Build & Verification Guide

This guide documents exact build requirements, toolchain provisioning on Windows, build profiles, packaging, and test execution for the workspace in `d:\Project-Code\TDM`.

---

## 1. Host Environment Audit (Observed on This Machine)

| Tool / Component | Required Version / Role | Current Host Status |
|---|---|---|
| **Rust Toolchain** | `stable` (`>= 1.98`, `rustfmt`, `clippy`) per `rust-toolchain.toml` | **Installed:** `rustc 1.100.1`, `cargo 1.100.1` (`x86_64-pc-windows-msvc` active; `x86_64-pc-windows-gnu` also installed) |
| **MSVC C/C++ Build Tools & Windows SDK** | VS 2022 C++ tools + Windows 10/11 SDK | **Installed:** `C:\Program Files (x86)\Microsoft Visual Studio\2022\BuildTools` |
| **CMake** | Required by `wreq` (BoringSSL) & `aws-lc-sys` | **Installed:** `C:\Program Files\CMake\bin\cmake.exe` |
| **Git** | Source control & `build.rs` `MDM_COMMIT` | **Installed:** `git version 2.45.1.windows.1` |
| **NASM** | `2.16.03+` — required on Windows x64/x86 to assemble BoringSSL (`wreq`) & AWS-LC | **Missing** (`C:\Program Files\NASM\nasm.exe` not found) |
| **LLVM (`libclang.dll`)** | Required by `bindgen` for BoringSSL (`wreq`) and `rquickjs` (x86/ARM64) | **Missing** (`C:\Program Files\LLVM\bin\libclang.dll` not found) |
| **Inno Setup 6** | `6.3+` (`ISCC.exe`) — builds Windows `-setup.exe` installer | **Missing** (`ISCC.exe` not found) |
| **Python 3** | `3.12+` (+ `Pillow`) — `i18n/extract.py`, `smoke.py`, `symbols.py`, `build_icon.py`, `locales.py` | **Missing on PATH** (only Windows Store stub present) |
| **Node.js** | `22+` — `tools/extension/{test.mjs, check-pack.mjs, e2e.mjs}` | **Missing** (`node` not found) |

---

## 2. Provisioning Missing Build Tools (Windows)

Run the following in an elevated/standard PowerShell terminal as appropriate, then restart the shell so `PATH` and `LIBCLANG_PATH` refresh:

```powershell
winget install Kitware.CMake LLVM.LLVM NASM.NASM JRSoftware.InnoSetup Python.Python.3.12 OpenJS.NodeJS.LTS
```

Verify environment variables and tool resolution:

```powershell
$env:LIBCLANG_PATH = "C:\Program Files\LLVM\bin"
cmake --version
nasm -v
python --version
node --version
& "${env:ProgramFiles(x86)}\Inno Setup 6\ISCC.exe" /?
```

If generating icons (`tools/icon/build_icon.py`) or GeoIP/installer scripts:
```powershell
python -m pip install pillow
```

For cross-architecture Windows builds (`arm64` or `x86`):
```powershell
rustup target add aarch64-pc-windows-msvc i686-pc-windows-msvc
```
Note: `aarch64-pc-windows-msvc` uses `.cargo/windows-arm64.cmake` (with `clang-cl` from LLVM and `OPENSSL_NO_ASM=ON`, no NASM required).

---

## 3. Critical Workspace Build Configuration

Defined in `.cargo/config.toml` and `Cargo.toml`:
- **Static C Runtime (`+crt-static`):** Applied to `x86_64-pc-windows-msvc`, `aarch64-pc-windows-msvc`, and `i686-pc-windows-msvc`. Eliminates dependency on `VCRUNTIME140.dll`.
- **AWS-LC Entropy Setting:** `AWS_LC_SYS_NO_JITTER_ENTROPY = "1"` prevents CPU timing jitter startup aborts on VMs/certain CPUs.
- **Release Profile (`[profile.release]`):** `lto = "fat"`, `codegen-units = 1`, `debug = "line-tables-only"`, `opt-level = "s"` (vectorized size optimization; keeps PDBs for Breakpad symbolication without bloating shipped binaries).
- **Windows Linker Flags (`crates/app/build.rs`):**
  - `/SUBSYSTEM:WINDOWS,5.02` (preserves classic 3 px dialog border metrics)
  - `/DELAYLOAD:opengl32.dll` + `delayimp.lib` (allows loading Mesa `llvmpipe` before `System32\opengl32.dll`)
  - `winresource` embeds `.ico` and PE version metadata (does not fail the build if `rc.exe` is missing, emits a warning).

---

## 4. Building from Source

### 4.1 Full Workspace Build (With `browser-connection` / BoringSSL)
Requires `CMake`, `LLVM` (`libclang`), and `NASM`:
```powershell
# Debug build
cargo build

# Release build (all workspace binaries)
cargo build --release
```
Outputs in `target\release\` (currently named for MDM until TDM rebranding):
- `misterdownloadmanager.exe` (desktop GUI + `--cli` + `--headless` + `--crash-monitor`)
- `misterdownloadmanager-cli.exe` (CLI launcher)
- `misterdownloadmanager-nmhost.exe` (browser native messaging host)
- `misterdownloadmanager-mcp.exe` (MCP stdio server)

### 4.2 Fast Build Without BoringSSL (`--no-default-features`)
If `NASM` or `LLVM` is not yet installed, `tdm-app` can still be built without the `browser-connection` feature (disables `wreq`/BoringSSL TLS impersonation fallback):
```powershell
cargo build -p tdm-app --no-default-features
```
*(Note: `tdm-engine` tests or crates without `browser-connection` also build without BoringSSL.)*

### 4.3 Linting & Formatting
```powershell
cargo fmt --all --check
cargo clippy --all-targets
```

---

## 5. Packaging & Release Artifacts (Windows)

### 5.1 Browser Extension Packaging & Validation
```powershell
# Build target/extension/{chromium, firefox, safari, chrome-store} + zips/.xpi
.\tools\extension\pack.ps1

# Validate manifests, locales, and UNPACKED_ID key hash
node tools\extension\check-pack.mjs
```

### 5.2 Windows Installer, Portable Zip, and Plain Zip
Builds the 4 release executables with path-remapped debug info (`--remap-path-prefix`) and `+crt-static`, packs the extension, compiles `tools/installer/mdm.iss` with Inno Setup, and writes `SHA256SUMS.txt` into `target\dist\`:
```powershell
# x64 (default)
.\tools\installer\build.ps1

# ARM64 or 32-bit x86
.\tools\installer\build.ps1 -Arch arm64
.\tools\installer\build.ps1 -Arch x86

# Package using already-built release binaries
.\tools\installer\build.ps1 -NoBuild
```
Optional Authenticode code signing during packaging:
```powershell
$env:MDM_SIGN_COMMAND = 'signtool sign /fd sha256 /tr http://timestamp.digicert.com /td sha256 /a $f'
.\tools\installer\build.ps1
```

### 5.3 Post-Build Smoke Test & Crash Symbols
```powershell
# Verify PE architectures, MCP version, and 3 MB local HTTP download via CLI
python tools\installer\smoke.py --arch x64

# Generate Breakpad .sym archive from .pdb files (requires dump_syms download/cache)
python tools\installer\symbols.py --arch x64
```

---

## 6. Running Tests

### 6.1 Rust Unit & Integration Tests
```powershell
# Full workspace suite (runs unit tests + engine/labserver/nmhost/remote/mcp/crash tests)
cargo test

# Targeted crate suites
cargo test -p tdm-engine
cargo test -p tdm-torrent
cargo test -p tdm-tools
cargo test -p tdm-nmhost
cargo test -p tdm-app --lib
```
Note: `crates/app/tests/` includes 11 `#[ignore]` Windows GUI/tray/freeze/IAT/wake-timer tests (`close_without_tray`, `disk_beside_window`, `freeze_report`, `startup_tray`, etc.) that launch real windows and interact with the desktop session; run individually when testing Windows UI regressions:
```powershell
cargo test -p tdm-app --test exit_handover -- --ignored --test-threads=1
```

### 6.2 Extension, i18n & Security Checks
```powershell
# Extension unit tests (mocked browser APIs)
node tools\extension\test.mjs

# Extension real headless browser E2E (requires Chrome/Edge/Brave/Firefox installed)
node tools\extension\e2e.mjs

# Verify i18n/en.tsv matches source code
python tools\i18n\extract.py

# Verify extension locales match i18n catalogs
python tools\extension\locales.py

# Static supply-chain scan
python tools\security\scan_suspicious.py
```

---

## 7. Common Windows Build Troubleshooting

1. **`nasml` / `nasm` not found when building `aws-lc-sys` or `boring-sys`:** Install `NASM.NASM` and ensure `C:\Program Files\NASM` is in `PATH`, or use `-p tdm-app --no-default-features` for quick UI-only iteration.
2. **`Unable to find libclang` during `bindgen`:** Install `LLVM.LLVM` and set `LIBCLANG_PATH=C:\Program Files\LLVM\bin`.
3. **`VCRUNTIME140.dll` missing on target PC:** Verify you did not override `CARGO_ENCODED_RUSTFLAGS` / `.cargo/config.toml` without including `-Ctarget-feature=+crt-static`.
4. **Antivirus locking newly built `.exe` or `.zip` during `build.ps1`:** `build.ps1` retries zip creation 10 times; excluding `d:\Project-Code\TDM\target` from Windows Defender real-time scanning dramatically speeds up builds and packaging.
5. **Inno Setup fails on `#include "languages.iss"`:** Run `python tools/installer/languages.py` if `languages.iss` or `.isl` files are missing or stale (committed in upstream repo).
