# Contributing to Insightron

Thank you for your interest in contributing to **Insightron**! 🎉

Insightron is a Free and Open Source Software (FOSS) project dedicated to providing private, fast, and accessible AI audio transcription for everyone—from casual podcast listeners and researchers to enterprise teams. We welcome contributions of all forms: code, documentation, bug reports, feature suggestions, UI designs, and translations.

---

## Table of Contents

- [Code of Conduct](#code-of-conduct)
- [How Can I Contribute?](#how-can-i-contribute)
  - [Reporting Bugs](#reporting-bugs)
  - [Suggesting Enhancements](#suggesting-enhancements)
  - [Improving Documentation](#improving-documentation)
  - [Writing Code](#writing-code)
- [FOSS Architecture & Design Principles](#foss-architecture--design-principles)
- [Development Setup](#development-setup)
- [Development Workflow](#development-workflow)
- [Code Style & Standards](#code-style--standards)
- [Testing Guidelines](#testing-guidelines)
- [Submitting a Pull Request](#submitting-a-pull-request)
- [Community & Support](#community--support)

---

## Code of Conduct

This project and everyone participating in it is governed by our [Code of Conduct](CODE_OF_CONDUCT.md). By participating, you are expected to uphold this code. Please report unacceptable behavior following the guidelines in that document.

---

## How Can I Contribute?

### Reporting Bugs

Before creating a bug report, please check existing issues to see if the problem has already been reported.

When filing a bug via our [Issue Tracker](https://github.com/shanmugavedhan/Insightron/issues):
- Use the **Bug Report** template.
- Specify your Operating System, Python version, and model size.
- Include minimal, reproducible steps and error traceback output.

### Suggesting Enhancements

Have an idea to make Insightron faster, cleaner, or more capable?
- Open an issue using the **Feature Request** template.
- Explain the use case, why this helps users, and any potential alternatives you've considered.

### Improving Documentation

Documentation is just as important as code! You can help by:
- Enhancing the [User Manual](docs/USER_MANUAL.md) with clearer tutorials or FAQs.
- Clarifying installation instructions for specific Linux distributions, macOS versions, or Windows configurations.
- Translating guides or adding workflow recipes.

---

## FOSS Architecture & Design Principles

Insightron follows an open, modular, and privacy-respecting architecture:

```
Insightron/
├── insightron/
│   ├── app/              # User-facing entry points (GUI, CLI, batch runner)
│   ├── core/             # Framework utilities (config, bus, resources, memory, VAD)
│   ├── services/         # Core business logic (transcription pipeline, multi-pass, formatting)
│   ├── ui/               # Reusable GUI widgets and visual components
│   └── utils/            # General helpers (audio conversion, time formatting)
├── automation/           # Standalone installation and setup scripts
├── docs/                 # Documentation & User Manual
├── tests/                # Test suite
└── config.toml           # Default configuration schema
```

### Core Architectural Tenets

1. **100% Offline-First & Private**:
   - Insightron runs completely on the user's hardware.
   - Never add unsolicited network requests, analytics, beacons, or telemetry.
   - External network access is strictly limited to model downloads from Hugging Face or user-configured remote LLM endpoints.

2. **Decoupled Architecture**:
   - The transcription pipeline (`insightron.services.transcription`) operates independently of any UI.
   - UIs (desktop GUI, CLI, future web/daemon interfaces) interact with services through well-defined contracts and the event message bus (`insightron.core.bus`).

3. **Repository-Independent Runtime**:
   - Insightron must be fully usable as an installed software package (`pip install insightron`), not just a cloned git repository.
   - Configuration files and user state must respect OS standards (`%APPDATA%`, `~/.config/insightron`), falling back to local files only when running in portable mode.

4. **Resource Efficiency**:
   - Optimize for low-latency startup with lazy imports.
   - Keep memory usage bounded with dynamic chunking and explicit garbage collection.

---

## Development Setup

### Prerequisites

- **Python**: Version 3.10, 3.11, or 3.12 (Python 3.13+ is in preview for certain scientific wheels).
- **Git**: For version control.
- **FFmpeg**: Required for decoding non-WAV audio formats (`.mp3`, `.m4a`, `.aac`, etc.).
  - Windows: `winget install Gyan.FFmpeg` or `choco install ffmpeg`
  - macOS: `brew install ffmpeg`
  - Linux: `sudo apt install ffmpeg` (Ubuntu/Debian) or `sudo pacman -S ffmpeg` (Arch)

### Clone & Virtual Environment

1. Fork the repository on GitHub, then clone your fork:
   ```bash
   git clone https://github.com/<your-username>/Insightron.git
   cd Insightron
   ```

2. Create and activate a clean virtual environment:
   ```bash
   # Linux / macOS
   python3 -m venv .venv
   source .venv/bin/activate

   # Windows (PowerShell)
   python -m venv .venv
   .\.venv\Scripts\Activate.ps1

   # Windows (Command Prompt)
   python -m venv .venv
   .\.venv\Scripts\activate.bat
   ```

3. Upgrade `pip` and install Insightron in editable mode with development dependencies:
   ```bash
   pip install --upgrade pip
   pip install -e ".[dev,llm]"
   ```

4. Verify your environment:
   ```bash
   python -m insightron.app.main --check
   ```

---

## Development Workflow

1. **Create a Topic Branch**:
   ```bash
   git checkout -b feature/my-awesome-improvement
   # or
   git checkout -b fix/audio-decoder-leak
   ```

2. **Make Your Changes**: Keep commits focused and logically grouped.

3. **Verify Functionality**:
   - Test GUI: `python -m insightron.app.main`
   - Test CLI: `python -m insightron.app.cli.cli --help`
   - Test Batch: `python -m insightron.app.main batch -i <test_folder>`

---

## Code Style & Standards

We use [Ruff](https://github.com/astral-sh/ruff) for lightning-fast linting and code formatting.

- **Check code quality**:
  ```bash
  ruff check .
  ```

- **Format code automatically**:
  ```bash
  ruff format .
  ```

### Guidelines
- **Type Annotations**: Use Python standard type hints (`typing` / `dataclasses`) for all new functions and class methods.
- **Docstrings**: Provide concise docstrings for public classes and functions explaining parameters, return values, and behavior.
- **Preserve Comments**: Maintain documentation integrity. Do not strip existing explanations or architectural notes.

---

## Testing Guidelines

Run tests using `pytest`:

```bash
# Run all standard tests
pytest

# Run with verbose output
pytest -v

# Run only unit tests
pytest -m unit

# Filter out long-running model downloads
pytest -m "not model_download and not slow"
```

When adding a new feature or fixing a bug, please include corresponding unit or integration tests under the `tests/` directory.

---

## Submitting a Pull Request

1. **Push your branch to GitHub**:
   ```bash
   git push origin feature/my-awesome-improvement
   ```

2. **Open a Pull Request**:
   - Navigate to the original repository on GitHub.
   - Click **New Pull Request** and choose your fork/branch.
   - Fill out the provided [Pull Request Template](.github/pull_request_template.md).

3. **Review Process**:
   - Maintainers will review your PR, run CI checks, and provide feedback.
   - Address any requested changes with new commits pushed to your branch.

---

## Community & Support

- **Discussions & Ideas**: [GitHub Discussions](https://github.com/shanmugavedhan/Insightron/discussions)
- **Issue Tracker**: [GitHub Issues](https://github.com/shanmugavedhan/Insightron/issues)
- **License**: MIT License (see [LICENSE](LICENSE))

Thank you for helping make open source speech-to-text faster, simpler, and private for everyone! ❤️
