@echo off
setlocal

echo ============================================
echo   Gear Programming Language - Installer Build
echo ============================================
echo.

REM Step 1: Build release binary
echo [1/3] Building Gear release binary...
cargo build --release
if %ERRORLEVEL% neq 0 (
    echo ERROR: cargo build --release failed!
    exit /b 1
)
echo Done.
echo.

REM Step 2: Find Inno Setup compiler
echo [2/3] Locating Inno Setup compiler...
set "ISCC_PATH="
for %%P in (
    "C:\Program Files (x86)\Inno Setup 6\iscc.exe"
    "C:\Program Files\Inno Setup 6\iscc.exe"
    "%LOCALAPPDATA%\Programs\Inno Setup 6\iscc.exe"
    "C:\Program Files (x86)\Inno Setup 5\iscc.exe"
    "C:\Program Files\Inno Setup 5\iscc.exe"
) do (
    if exist %%P (
        set "ISCC_PATH=%%~P"
        goto found_iscc
    )
)

echo ERROR: Inno Setup compiler (iscc.exe) not found!
echo Please install Inno Setup 6 from: https://jrsoftware.org/isdl.php
exit /b 1

:found_iscc
echo Found: %ISCC_PATH%
echo.

REM Step 3: Compile installer
echo [3/3] Compiling installer...
"%ISCC_PATH%" "installer\gear.iss"
if %ERRORLEVEL% neq 0 (
    echo ERROR: Inno Setup compilation failed!
    exit /b 1
)
echo.
echo ============================================
echo   Build complete!
echo   Installer: installer\output\GearSetup-0.1.0.exe
echo ============================================

endlocal
