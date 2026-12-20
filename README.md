# 🎤 Insightron v4.1.1 - AI Audio Transcriber

<p align="center">
  <strong>Transform spoken audio into beautifully structured, actionable insights with lightning-fast local AI.</strong>
</p>

<p align="center">
  <a href="LICENSE"><img src="https://img.shields.io/badge/License-MIT-blue.svg" alt="License: MIT"></a>
  <img src="https://img.shields.io/badge/Python-3.10%20%7C%203.11%20%7C%203.12-blue" alt="Python 3.10+">
  <img src="https://img.shields.io/badge/Platform-Windows%20%7C%20macOS%20%7C%20Linux-lightgrey" alt="Platform">
  <img src="https://img.shields.io/badge/Privacy-100%25%20Offline%20%26%20Local-success" alt="100% Offline & Private">
  <img src="https://img.shields.io/badge/Engine-faster--whisper%20(CTranslate2)-orange" alt="Whisper Engine">
  <a href="docs/USER_MANUAL.md"><img src="https://img.shields.io/badge/User%20Manual-Read%20Guide-green" alt="User Manual"></a>
</p>

---

## 🌟 Choose Your Path

* **👥 Just want to transcribe audio on your computer?**
  👉 Head straight to the [**Quick Start for End Users**](#-quick-start-for-end-users) and our [**User Manual**](docs/USER_MANUAL.md). You don't need any developer knowledge!

* **💻 Are you a developer or command-line power user?**
  👉 Check out [**Developer & CLI Quick Start**](#-developer--cli-quick-start) and the [**Contributing Guide**](CONTRIBUTING.md).

---

## 🚀 Quick Start for End Users

Insightron is available as a full desktop application with a clean, dark-themed graphical interface.

### 1. Requirements (One-Time Setup)
1. **Python**: Download and install **Python 3.10, 3.11, or 3.12** from [python.org](https://www.python.org/downloads/). *(On Windows, make sure to check "Add Python to PATH" during installation).*
2. **FFmpeg** (Required to decode MP3/M4A/video audio):
   * **Windows**: `winget install Gyan.FFmpeg`
   * **macOS**: `brew install ffmpeg`
   * **Linux**: `sudo apt install ffmpeg`

### 2. Launch the Application

* **Windows**: Double-click **`run_insightron.bat`**
* **Linux / macOS**: Run **`./run_insightron.sh`**

*On first launch, Insightron automatically configures any missing dependencies and opens the desktop interface.*

📖 **Need a complete step-by-step walkthrough of the interface, settings, and model recommendations?**
Check out the **[Insightron User Manual](docs/USER_MANUAL.md)**!

---

## 💻 Developer & CLI Quick Start

### Installation

```bash
# Clone the repository
git clone https://github.com/shanmugavedhan/Insightron.git
cd Insightron

# Create and activate virtual environment (Windows PowerShell)
python -m venv .venv
.\.venv\Scripts\Activate.ps1

# (Linux / macOS)
# python3 -m venv .venv && source .venv/bin/activate

# Install in editable mode
pip install -U pip
pip install -e .

# Optional: NVIDIA GPU CUDA acceleration (Windows / cuBLAS 12)
pip install nvidia-cublas-cu12

# Optional: Multi-pass LLM & Developer tools
pip install -e ".[dev,llm]"
```

> **Note for NVIDIA GPUs on Windows:** `ctranslate2` requires `cublas64_12.dll` for GPU acceleration. Installing `nvidia-cublas-cu12` enables automatic `cuda/int8_float16` inference in both the Rust CLI and Python app (otherwise Insightron automatically falls back to CPU `int8`). Verify with `.\target\release\insightron.exe --check`.

### Run Options

```bash
# 1. Desktop Graphical Interface (GUI - Python)
insightron
# or: python -m insightron.app.main

# 2. Rust CLI (Fast local orchestration, cache-first faster-whisper, single-load batching)
cargo build --release
.\target\release\insightron.exe --check
.\target\release\insightron.exe interview.mp3 -m small -f paragraphs --subtitles srt
.\target\release\insightron.exe rec1.wav rec2.wav --batch -m small --local-only
.\target\release\insightron.exe --download-only -m medium

# Tip: On Windows with an NVIDIA GPU, install cuBLAS 12 to enable CUDA acceleration:
#   pip install nvidia-cublas-cu12

# 3. Python Command Line Interface (CLI)
insightron-cli interview.mp3 -m medium -f paragraphs
insightron-cli audio.wav -m large-v3 -l es --verbose

# 4. Hardware Health & System Resource Check (Python)
python -m insightron.app.main --check
```

---

## ✨ Features

- 🔒 **100% Local & Private**: Audio files never leave your computer. No cloud accounts, zero telemetry, zero privacy leaks.
- ⚡ **Adaptive Speed**: Up to 6x faster than real-time playback via `faster-whisper` (CTranslate2 INT8/FP16 quantization).
- 🎨 **Modern Desktop GUI**: Intuitive, responsive dark-themed interface built with CustomTkinter.
- 📦 **Automated Batch Queue**: Drop 100 audio files and let Insightron transcribe them in parallel with retry and circuit-breaker protection.
- 🔴 **Real-Time Microphone Transcription**: Live voice-to-text with Silero Voice Activity Detection (VAD).
- ✍️ **Intelligent Formatting Profiles**:
  - `paragraphs` (Smart sentence & pause clustering)
  - `meeting_notes` (Action items & key highlights)
  - `study_notes` (Structured educational headings & takeaways)
  - `bullets` (Crisp briefing bullets)
  - `thinking_session` (Stream-of-consciousness filler-cleaned dictation)
- 🧠 **Optional Multi-Pass Refinement**: Contextual LLM restoration and emotion mapping for deep speech analysis.
- 🌍 **100+ Languages**: Automatic language identification and high-fidelity multi-language transcription.

---

## 📐 FOSS Friendly Architecture

Insightron is architected with strict separation of concerns, ensuring core business logic is completely decoupled from presentation layers and platform storage:

```mermaid
flowchart TD
    subgraph UI_Layer["User Entrypoints & UI"]
        GUI["Desktop GUI (CustomTkinter)"]
        CLI["Command Line (insightron-cli)"]
        BATCH["Batch Engine (CLI/Worker)"]
        LAUNCH["One-Click Launchers (.bat / .sh)"]
    end

    subgraph Core_Bus["Core Infrastructure"]
        BUS["Message Bus (Pub/Sub Events)"]
        CONFIG["Config Manager (XDG / APPDATA / TOML)"]
        RESOURCES["Resource Pool (CPU / RAM / CUDA Allocator)"]
        SETTINGS["User Settings Manager"]
    end

    subgraph Service_Layer["Transcription Services"]
        PRE["Audio Preprocessor (Denoise, LUFS, Trim)"]
        ENGINE["Transcription Engine (faster-whisper)"]
        VAD["Voice Activity Detection (Silero VAD)"]
        MULTIPASS["Multi-Pass LLM Refiner (Optional)"]
        FORMAT["Markdown & Note Formatter"]
    end

    subgraph Output_Layer["Outputs & Persistence"]
        MARKDOWN["Markdown Transcript (.md)"]
        TXT["Plain Text (.txt)"]
        SRT["Subtitles & Timestamps"]
    end

    GUI --> BUS
    CLI --> BUS
    BATCH --> BUS
    LAUNCH --> GUI

    BUS <--> CONFIG
    BUS <--> RESOURCES
    BUS <--> SETTINGS

    GUI --> ENGINE
    CLI --> ENGINE
    BATCH --> ENGINE

    ENGINE --> PRE
    ENGINE --> VAD
    ENGINE --> MULTIPASS
    ENGINE --> FORMAT

    FORMAT --> MARKDOWN
    FORMAT --> TXT
    FORMAT --> SRT
```

### Architecture Highlights
- **Repository Independence**: Configuration (`config.toml`) and user settings (`user_settings.json`) resolve against standard platform locations (`%APPDATA%/Insightron` or `~/.config/insightron`), allowing Insightron to be installed anywhere without polluting project checkouts.
- **Lazy Loading**: Heavy ML dependencies (`ctranslate2`, `torch`, `librosa`) are loaded lazily on demand, guaranteeing instantaneous CLI and app startup.
- **Event-Driven Core**: Components communicate asynchronously via a lightweight, thread-safe publish-subscribe message bus (`insightron.core.bus`).

---

## 📁 Repository Structure

```
Insightron/
├── insightron/                  # Main Python package
│   ├── app/                     # User entry points (GUI, CLI, batch)
│   │   ├── cli/                 # Command-line interface
│   │   ├── gui/                 # Desktop graphical interface
│   │   └── main.py              # Unified entry point
│   ├── core/                    # Core infrastructure & configuration
│   │   ├── bus.py               # Event message bus
│   │   ├── config/              # TOML configuration loader & models
│   │   ├── resources.py         # Dynamic hardware & memory allocator
│   │   ├── settings_manager.py  # User settings persistence
│   │   └── vad.py               # Voice activity detection
│   ├── services/                # Business logic & ML pipelines
│   │   ├── batch/               # Batch worker pool & circuit breaker
│   │   ├── realtime/            # Real-time microphone capture
│   │   └── transcription/       # Transcription engines, audio filters, LLM refiner
│   ├── ui/                      # Reusable UI widgets and meters
│   └── utils/                   # Audio and format utilities
├── automation/                  # Bundled setup & dependency scripts
├── docs/                        # Complete documentation suite
│   ├── USER_MANUAL.md           # End-user handbook
│   ├── ARCHITECTURE.md          # Architectural deep dive
│   ├── STRUCTURE.md             # Codebase layout & mermaid diagrams
│   ├── BATCH_PROCESSING.md      # Batch operations guide
│   └── LLM_USAGE.md             # Multi-pass LLM integration
├── run_insightron.bat           # One-click Windows desktop launcher
├── run_insightron.sh            # One-click Linux / macOS desktop launcher
├── insightron.desktop           # Linux desktop environment entry
├── config.toml                  # Default configuration reference
├── CONTRIBUTING.md              # Contributor guide & standards
├── CODE_OF_CONDUCT.md           # Community guidelines (Contributor Covenant)
├── SECURITY.md                  # Security & offline privacy policy
├── LICENSE                      # MIT Open Source License
└── pyproject.toml               # Modern packaging metadata
```

---

## 🛠️ Configuration

Configuration is managed via `config.toml`. Insightron searches for your configuration in the following order:
1. Environment variable `INSIGHTRON_CONFIG`
2. Current working directory `config.toml`
3. Platform user config:
   - **Windows**: `%APPDATA%\Insightron\config.toml`
   - **Linux / macOS**: `~/.config/insightron/config.toml`
4. Bundled package defaults

Key settings include:
```toml
[model]
name = "medium"          # tiny, base, small, medium, large-v3, distil-large-v2
compute_type = "int8"    # int8, float16, int8_float16
device = "auto"          # auto, cuda, cpu

[audio_preprocess]
enabled = true           # Noise reduction, loudness normalization (-23 LUFS)

[runtime]
transcription_folder = "transcriptions"
```

---

## 🤝 Contributing

We warmly welcome all contributions! Whether you want to fix a bug, suggest a feature, improve our documentation, or translate the application, check out our **[Contributing Guide (CONTRIBUTING.md)](CONTRIBUTING.md)**.

Please note that this project is released with a **[Code of Conduct (CODE_OF_CONDUCT.md)](CODE_OF_CONDUCT.md)**.

---

## 📜 License

Insightron is licensed under the permissive **[MIT License](LICENSE)**.
You are free to use, modify, distribute, and integrate it into your own personal or commercial workflows.

---

<p align="center">
  <strong>Happy Transcribing! 🎤✨</strong><br>
  <sub>Built with ❤️ by Shanmugavedhan and the Insightron open source community.</sub>
</p>
