@echo off
REM AltWave - Create Global Shortcut Script
REM This script creates a shortcut to AltWave.exe in the Start Menu

setlocal enabledelayedexpansion

REM Check for administrator privileges
net session >nul 2>&1
if %errorLevel% neq 0 (
    echo [ERROR] This script requires administrator privileges.
    echo Please run as administrator.
    pause
    exit /b 1
)

REM Find AltWave.exe
set "EXE_PATH="
set "ICON_PATH="

REM Check target/release/AltWave.exe first
if exist "%~dp0target\release\AltWave.exe" (
    set "EXE_PATH=%~dp0target\release\AltWave.exe"
    echo [INFO] Found AltWave.exe in target\release\
) else if exist "%~dp0AltWave.exe" (
    set "EXE_PATH=%~dp0AltWave.exe"
    echo [INFO] Found AltWave.exe in current folder
) else (
    echo [ERROR] AltWave.exe not found!
    echo Searched in:
    echo   - %~dp0target\release\AltWave.exe
    echo   - %~dp0AltWave.exe
    pause
    exit /b 1
)

REM Find icon file
if exist "%~dp0res\icon.ico" (
    set "ICON_PATH=%~dp0res\icon.ico"
    echo [INFO] Found icon at res\icon.ico
) else (
    echo [WARN] Icon not found at res\icon.ico, using default
    set "ICON_PATH="
)

REM Create Start Menu shortcut location
set "START_MENU=%ProgramData%\Microsoft\Windows\Start Menu\Programs"
set "SHORTCUT_PATH=%START_MENU%\AltWave.lnk"

echo.
echo [INFO] Creating shortcut...
echo   Target: %EXE_PATH%
echo   Shortcut: %SHORTCUT_PATH%

REM Use PowerShell to create the shortcut
set "PS_SCRIPT="
if defined ICON_PATH (
    set "PS_SCRIPT=$WshShell = New-Object -ComObject WScript.Shell; $Shortcut = $WshShell.CreateShortcut('%SHORTCUT_PATH%'); $Shortcut.TargetPath = '%EXE_PATH%'; $Shortcut.WorkingDirectory = '%~dp0'; $Shortcut.IconLocation = '%ICON_PATH%'; $Shortcut.Description = 'AltWave - Hotkey Sound Effects'; $Shortcut.Save()"
) else (
    set "PS_SCRIPT=$WshShell = New-Object -ComObject WScript.Shell; $Shortcut = $WshShell.CreateShortcut('%SHORTCUT_PATH%'); $Shortcut.TargetPath = '%EXE_PATH%'; $Shortcut.WorkingDirectory = '%~dp0'; $Shortcut.Description = 'AltWave - Hotkey Sound Effects'; $Shortcut.Save()"
)

powershell.exe -NoProfile -ExecutionPolicy Bypass -Command "%PS_SCRIPT%"

if %errorLevel% equ 0 (
    echo.
    echo [SUCCESS] Shortcut created successfully!
    echo   Location: %SHORTCUT_PATH%
    echo.
    echo You can now find "AltWave" in the Start Menu.
) else (
    echo.
    echo [ERROR] Failed to create shortcut.
    pause
    exit /b 1
)

REM Also create desktop shortcut if desktop folder exists
set "DESKTOP=%PUBLIC%\Desktop"
if exist "%DESKTOP%" (
    set "DESKTOP_SHORTCUT=%DESKTOP%\AltWave.lnk"
    echo.
    echo [INFO] Creating desktop shortcut...
    if defined ICON_PATH (
        set "PS_SCRIPT=$WshShell = New-Object -ComObject WScript.Shell; $Shortcut = $WshShell.CreateShortcut('%DESKTOP_SHORTCUT%'); $Shortcut.TargetPath = '%EXE_PATH%'; $Shortcut.WorkingDirectory = '%~dp0'; $Shortcut.IconLocation = '%ICON_PATH%'; $Shortcut.Description = 'AltWave - Hotkey Sound Effects'; $Shortcut.Save()"
    ) else (
        set "PS_SCRIPT=$WshShell = New-Object -ComObject WScript.Shell; $Shortcut = $WshShell.CreateShortcut('%DESKTOP_SHORTCUT%'); $Shortcut.TargetPath = '%EXE_PATH%'; $Shortcut.WorkingDirectory = '%~dp0'; $Shortcut.Description = 'AltWave - Hotkey Sound Effects'; $Shortcut.Save()"
    )
    powershell.exe -NoProfile -ExecutionPolicy Bypass -Command "%PS_SCRIPT%"
    if !errorLevel! equ 0 (
        echo [SUCCESS] Desktop shortcut created!
    )
)

echo.
echo Done!
pause

