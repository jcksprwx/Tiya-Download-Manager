@echo off
setlocal EnableExtensions EnableDelayedExpansion

rem Tiya Download Manager - Windows Browser Integration Helper
rem Verifies installation files and native messaging host registration,
rem logs diagnostics, and launches the Browser Extension Installation Wizard.
rem
rem Exit codes:
rem   0 = Verified and wizard launched
rem   1 = TDM installation directory or executables missing
rem   2 = Extension package files missing
rem   3 = Native messaging host registration missing
rem   4 = Failed to launch Browser Extension Installation Wizard

set "LOG_DIR=%LOCALAPPDATA%\TiyaDownloadManager"
if not exist "%LOG_DIR%" mkdir "%LOG_DIR%" >nul 2>&1
set "LOG_FILE=%LOG_DIR%\browser-setup.log"

call :log "=== TDM Browser Setup Helper started ==="

rem Resolve installation directory: explicit arg1, script folder, per-user, or all-users.
set "INSTALL_DIR="
if not "%~1"=="" if exist "%~1\TiyaDownloadManager.exe" set "INSTALL_DIR=%~1"
if not defined INSTALL_DIR if exist "%~dp0TiyaDownloadManager.exe" set "INSTALL_DIR=%~dp0"
if not defined INSTALL_DIR if exist "%LOCALAPPDATA%\Programs\Tiya Download Manager\TiyaDownloadManager.exe" set "INSTALL_DIR=%LOCALAPPDATA%\Programs\Tiya Download Manager"
if not defined INSTALL_DIR if exist "%ProgramFiles%\Tiya Download Manager\TiyaDownloadManager.exe" set "INSTALL_DIR=%ProgramFiles%\Tiya Download Manager"
if not defined INSTALL_DIR if exist "%ProgramFiles(x86)%\Tiya Download Manager\TiyaDownloadManager.exe" set "INSTALL_DIR=%ProgramFiles(x86)%\Tiya Download Manager"

if not defined INSTALL_DIR (
    call :log "ERROR: Tiya Download Manager installation directory not found."
    exit /b 1
)
if "%INSTALL_DIR:~-1%"=="\" set "INSTALL_DIR=%INSTALL_DIR:~0,-1%"
call :log "Install directory: %INSTALL_DIR%"

set "APP_EXE=%INSTALL_DIR%\TiyaDownloadManager.exe"
set "HOST_EXE=%INSTALL_DIR%\TiyaDownloadManager-nmhost.exe"
if not exist "%APP_EXE%" (
    call :log "ERROR: Missing %APP_EXE%"
    exit /b 1
)
if not exist "%HOST_EXE%" (
    call :log "ERROR: Missing %HOST_EXE%"
    exit /b 1
)

rem Verify extension files are present.
set "CHROMIUM_MANIFEST=%INSTALL_DIR%\extension\chromium\manifest.json"
set "FIREFOX_XPI=%INSTALL_DIR%\extension\tdm-firefox.xpi"
if not exist "%CHROMIUM_MANIFEST%" (
    call :log "ERROR: Missing Chromium extension manifest: %CHROMIUM_MANIFEST%"
    exit /b 2
)
if not exist "%FIREFOX_XPI%" (
    call :log "ERROR: Missing Firefox XPI package: %FIREFOX_XPI%"
    exit /b 2
)
call :log "Verified Chromium manifest and Firefox XPI."

rem Verify native messaging host registration in HKCU or HKLM.
set "HOST_REG_OK=0"
for %%K in (
    "HKCU\Software\Google\Chrome\NativeMessagingHosts\com.misterdownloadmanager.host"
    "HKLM\Software\Google\Chrome\NativeMessagingHosts\com.misterdownloadmanager.host"
    "HKCU\Software\Microsoft\Edge\NativeMessagingHosts\com.misterdownloadmanager.host"
    "HKLM\Software\Microsoft\Edge\NativeMessagingHosts\com.misterdownloadmanager.host"
    "HKCU\Software\Mozilla\NativeMessagingHosts\com.misterdownloadmanager.host"
    "HKLM\Software\Mozilla\NativeMessagingHosts\com.misterdownloadmanager.host"
) do (
    reg query %%K /ve >nul 2>&1 && set "HOST_REG_OK=1"
)
if "%HOST_REG_OK%"=="0" (
    call :log "ERROR: Native messaging host is not registered in HKCU or HKLM."
    exit /b 3
)
call :log "Verified native messaging host registration."

rem Launch the Browser Extension Installation Wizard without starting a duplicate main app.
call :log "Launching %APP_EXE% --browser-setup"
start "" "%APP_EXE%" --browser-setup
if errorlevel 1 (
    call :log "ERROR: Failed to launch %APP_EXE% --browser-setup"
    exit /b 4
)

call :log "Browser Extension Installation Wizard launched successfully."
exit /b 0

:log
echo [%DATE% %TIME%] %~1>> "%LOG_FILE%"
exit /b 0
