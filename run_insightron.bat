@echo off
setlocal EnableDelayedExpansion

title Insightron - AI Audio Transcriber

echo ====================================================
echo        Insightron - AI Audio Transcriber
echo       Local, Private, Lightning-Fast Whisper
echo ====================================================
echo.

REM Set current directory to project directory
cd /d "%~dp0"

REM 1. Detect Python executable
set "PYTHON_EXE="

if exist ".venv\Scripts\python.exe" (
    set "PYTHON_EXE=.venv\Scripts\python.exe"
    echo [INFO] Using virtual environment (.venv)
) else if exist "venv\Scripts\python.exe" (
    set "PYTHON_EXE=venv\Scripts\python.exe"
    echo [INFO] Using virtual environment (venv)
) else (
    where python >nul 2>&1
    if %errorlevel% equ 0 (
        set "PYTHON_EXE=python"
        echo [INFO] Using system Python
    )
)

if "%PYTHON_EXE%"=="" (
    echo [ERROR] Python was not found on your system!
    echo Please install Python 3.10 - 3.12 from https://www.python.org/downloads/
    echo Make sure to check "Add Python to PATH" during installation.
    echo.
    pause
    exit /b 1
)

REM 2. Quick pre-flight check
"%PYTHON_EXE%" -c "import faster_whisper, customtkinter" >nul 2>&1
if %errorlevel% neq 0 (
    echo [NOTICE] Insightron dependencies need to be set up first.
    echo Running automated setup...
    echo.
    call automation\setup\install_windows.bat
    if %errorlevel% neq 0 (
        echo [ERROR] Installation did not finish cleanly.
        pause
        exit /b 1
    )
)

REM 3. Launch Insightron GUI
echo.
echo Launching Insightron GUI...
"%PYTHON_EXE%" -m insightron.app.main %*

if %errorlevel% neq 0 (
    echo.
    echo [NOTICE] Insightron exited with code %errorlevel%.
    echo If this was unexpected, please check the console output above.
    pause
)
