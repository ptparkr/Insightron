#!/usr/bin/env bash
# ====================================================
#      Insightron - AI Audio Transcriber Launcher
# ====================================================

set -e

# Change to script directory
SCRIPT_DIR="$(cd "$(dirname "${BASH_SOURCE[0]}")" && pwd)"
cd "$SCRIPT_DIR"

echo "===================================================="
echo "       Insightron - AI Audio Transcriber"
echo "      Local, Private, Lightning-Fast Whisper"
echo "===================================================="
echo ""

# Detect Python
PYTHON_BIN=""

if [ -f ".venv/bin/python" ]; then
    PYTHON_BIN=".venv/bin/python"
    echo "[INFO] Using virtual environment (.venv)"
elif [ -f "venv/bin/python" ]; then
    PYTHON_BIN="venv/bin/python"
    echo "[INFO] Using virtual environment (venv)"
elif command -v python3 >/dev/null 2>&1; then
    PYTHON_BIN="python3"
    echo "[INFO] Using system python3"
elif command -v python >/dev/null 2>&1; then
    PYTHON_BIN="python"
    echo "[INFO] Using system python"
else
    echo "[ERROR] Python 3.10+ is required but not installed."
    echo "Please install Python from https://www.python.org or via your system package manager."
    exit 1
fi

# Check dependencies
if ! "$PYTHON_BIN" -c "import faster_whisper, customtkinter" >/dev/null 2>&1; then
    echo "[NOTICE] First-time setup: installing dependencies..."
    if [ -f "automation/setup/install_unix.sh" ]; then
        bash automation/setup/install_unix.sh
    else
        "$PYTHON_BIN" -m pip install -e .
    fi
fi

# Launch GUI
echo "Launching Insightron GUI..."
exec "$PYTHON_BIN" -m insightron.app.main "$@"
