# 📖 Insightron User Manual

**The Complete Guide to Using Insightron as Your Everyday Desktop Audio Transcriber**

---

## 🎯 Welcome to Insightron

**Insightron** is an artificial-intelligence-powered audio transcription application designed for writers, journalists, students, researchers, podcasters, and professionals. It converts spoken audio from meetings, lectures, interviews, voice memos, and podcasts into clean, accurate, and beautifully structured written text.

### Why Insightron?

* 🔒 **100% Private & Offline**: All processing happens entirely on your local machine. No audio files, text transcripts, or sensitive data are ever uploaded to cloud servers or third parties.
* ⚡ **Lightning Fast**: Powered by optimized Whisper engines (`faster-whisper`), running up to 4–6x faster than standard real-time playback.
* 🌍 **100+ Languages**: Automatic language detection and high-fidelity transcription across over 100 spoken languages.
* ✍️ **Intelligent Formatting**: Transforms disorganized speech into coherent paragraphs, structured bullet points, meeting summaries, or study notes.
* 🆓 **Free & Open Source Forever**: Zero subscriptions, zero paywalls, zero usage limits.

---

## 🚀 Quick Start (Running Insightron in 3 Steps)

You do **not** need to be a programmer or know how to write code to use Insightron. You only need Python installed once on your computer.

### Step 1: Install Python & FFmpeg (One-Time Setup)

1. **Python**: Download and install **Python 3.10, 3.11, or 3.12** from [python.org](https://www.python.org/downloads/).
   > [!IMPORTANT]
   > On Windows, ensure you check the box that says **"Add Python to PATH"** on the first screen of the installer!

2. **FFmpeg** (Required for reading MP3, M4A, AAC, and video files):
   * **Windows**: Open PowerShell and run:
     ```powershell
     winget install Gyan.FFmpeg
     ```
   * **macOS**: Open Terminal and run:
     ```bash
     brew install ffmpeg
     ```
   * **Linux (Ubuntu/Debian)**:
     ```bash
     sudo apt update && sudo apt install ffmpeg
     ```

### Step 2: Download or Install Insightron

Choose either method:

* **Method A (Easiest - Direct Launcher)**:
  Download the Insightron folder. Double-click:
  * **Windows**: Double-click `run_insightron.bat`
  * **Linux / Mac**: Double-click or run `run_insightron.sh`

  *The launcher will automatically configure required packages on first launch and open the desktop application.*

* **Method B (Via pip)**:
  Open your command prompt or terminal and type:
  ```bash
  pip install -e .
  insightron
  ```

---

## 🖥️ Graphical Interface (GUI) Walkthrough

When you launch Insightron, the main desktop window appears:

```
+-------------------------------------------------------------------------+
|  🎤 Insightron AI Transcriber                                  [_][O][X]|
+-------------------------------------------------------------------------+
|                                                                         |
|  [📂 Select Audio File / Drag & Drop Audio Here                       ] |
|                                                                         |
|  Current File:  interview_record_2026.mp3 (Duration: 34m 12s)          |
|                                                                         |
|  +--------------------------- Settings -------------------------------+  |
|  | Model:      [ Medium (Recommended)      v ]                        |  |
|  | Language:   [ Auto-Detect               v ]                        |  |
|  | Formatting: [ Smart Paragraphs          v ]                        |  |
|  | Audio Prep: [X] Noise Reduction  [X] Auto-Loudness  [X] Voice Trim |  |
|  +--------------------------------------------------------------------+  |
|                                                                         |
|  [ ▶ START TRANSCRIPTION ]       [ ⏹ CANCEL ]    [ ⚙ ADVANCED OPTIONS ]  |
|                                                                         |
|  Progress: [=========================>                 ] 58% (3.2x Realtime) |
|  Status: Transcribing segment 142 of 240...                             |
|                                                                         |
|  +------------------- Live Transcript Preview ------------------------+  |
|  | [04:12] We noticed a significant surge in customer engagement      |  |
|  | immediately following our Q2 release. Key drivers included...      |  |
|  +--------------------------------------------------------------------+  |
|                                                                         |
|  Output Folder: C:\Users\YourName\Documents\Insightron\transcriptions   |
|  [ 📂 Open Output Folder ]               [ 📋 Copy to Clipboard ]      |
+-------------------------------------------------------------------------+
```

### Key Controls Explained

1. **Select Audio File**: Click to browse your files, or drag-and-drop any audio or video recording directly into the app window.
2. **Model Selection**: Choose the AI brain size according to your computer's hardware (see model guide below).
3. **Language Selection**: Leave on **Auto-Detect** for multilingual or unknown speech, or select your specific language to boost accuracy.
4. **Formatting Style**: Select how you want the final transcript organized (paragraphs, notes, bullets).
5. **Start / Cancel**: Click **Start Transcription** to begin. The progress bar shows real-time progress and estimated completion time.
6. **Open Output Folder**: Instantly opens the folder containing your formatted Markdown transcript.

---

## 🧠 Which Whisper Model Should I Choose?

Insightron provides several model sizes. Each represents a different balance between speed, computer memory (RAM), and transcription accuracy:

| Model Name | Memory (RAM) Required | Speed | Recommended For | Accuracy |
| :--- | :--- | :--- | :--- | :--- |
| **`tiny`** | ~500 MB | ⚡⚡⚡⚡⚡ Ultra Fast | Quick voice memos, older computers, low memory | Good |
| **`base`** | ~1 GB | ⚡⚡⚡⚡ Fast | Casual dictation, podcasts with clear audio | Better |
| **`small`** | ~2 GB | ⚡⚡⚡ Balanced | Lectures, clear interviews, everyday audio | High |
| **`medium`** *(Recommended)* | ~4 GB | ⚡⚡ Very Accurate | Business meetings, technical terms, accents | Very High |
| **`large-v3`** | ~8 GB | ⚡ Maximum Fidelity | Complex terminology, background noise, low-volume speech | State-of-the-art |
| **`distil-large-v2`** | ~3 GB | ⚡⚡⚡⚡ Fast & Accurate | English podcasts, fast multi-hour batch files | Excellent |

> [!TIP]
> **Rule of Thumb**:
> * If your computer has **8 GB of RAM or less**: Select **`small`** or **`base`**.
> * If your computer has **16 GB of RAM or more**: Select **`medium`** (the gold standard for accuracy and speed).
> * For maximum accuracy on difficult audio: Select **`large-v3`**.

---

## 🎨 Formatting Styles & Output Modes

Spoken dialogue rarely matches written prose—people hesitate, repeat themselves, and wander between topics. Insightron includes built-in formatting modes to present your text in the exact layout you need:

### 1. Smart Paragraphs (`paragraphs` / `auto`)
* **Best for**: Interviews, essays, speeches, and podcasts.
* Groups spoken sentences into logical paragraphs based on pauses and topic shifts, eliminating run-on text.

### 2. Meeting Notes (`meeting_notes`)
* **Best for**: Zoom/Teams meetings, client calls, standups, and board discussions.
* Summarizes key discussions, decisions, and action items with timestamped speaker highlights.

### 3. Study Notes (`study_notes`)
* **Best for**: College lectures, audiobooks, webinars, and educational seminars.
* Organizes points into headings, key takeaways, and definitions for easy study and review.

### 4. Bullet Points (`bullets`)
* **Best for**: Quick brainstorming sessions, checklists, and executive briefings.
* Condenses the audio into concise bulleted highlights.

### 5. Thinking Session (`thinking_session`)
* **Best for**: Personal dictation while walking, driving, or brainstorming.
* Preserves stream-of-consciousness thoughts while cleaning up verbal filler words (like "um", "uh", "you know").

---

## 📁 Where Are Transcripts Saved?

By default, Insightron saves transcripts in your user directory:

* **Windows**: `Documents\Insightron\transcriptions` (or the `transcriptions/` folder inside the app directory).
* **Mac / Linux**: `~/Documents/Insightron/transcriptions` (or `~/.local/share/insightron/transcriptions`).

### File Formats

Transcripts are saved as clean **Markdown (`.md`)** files:
* Markdown files open in any text editor (Notepad, TextEdit, VS Code, Obsidian, Notion).
* They include complete audio metadata, date and time, model used, and timestamps (e.g., `[00:03:15]`).
* You can open, copy, or export them into Microsoft Word, Google Docs, or PDF with one click.

---

## 📦 Batch Processing (Transcribing Multiple Files at Once)

If you have a collection of recordings (for example, 20 interview files from a field study), you don't need to transcribe them one by one.

### Using Batch in the App

1. In the file picker, select **multiple files** (hold `Ctrl` on Windows or `Cmd` on Mac).
2. Insightron will queue all selected files and transcribe them sequentially.
3. You can minimize the window while Insightron works in the background.

### Using Batch from the Command Line

If you prefer a terminal command:
```bash
# Transcribe all MP3 files in a folder using the medium model
insightron batch -i "C:\Recordings" -m medium

# Or use the dedicated CLI
insightron-cli "C:\Recordings\*.mp3" --batch --workers 4
```

---

## 🎙️ Real-Time Microphone Transcription

Insightron can listen to your microphone and transcribe speech as you speak:

1. Launch Insightron.
2. Click the **Real-Time / Microphone** tab.
3. Select your input microphone from the dropdown list.
4. Click **Start Recording**.
5. Speak naturally into your microphone. Insightron uses Voice Activity Detection (VAD) to detect speech pauses and render text in real time.
6. Click **Stop** when finished; your live transcript is automatically saved.

---

## ⚡ Speed & Hardware Acceleration (GPU vs CPU)

Insightron runs efficiently on standard computer CPUs, but if your computer has a dedicated graphics card (NVIDIA GPU), you can achieve 4x to 8x faster performance!

### Running on NVIDIA GPU (CUDA)
If you have an NVIDIA GeForce, RTX, or Quadro card:
1. Ensure your standard NVIDIA graphics drivers are up to date.
2. Insightron automatically detects your CUDA card and sets compute mode to `auto` / `float16`.
3. An hour-long podcast can transcribe in **under 2 minutes** on modern RTX graphics cards!

### Running on CPU (Laptops and Desktops without GPU)
1. Insightron automatically optimizes CPU transcription using multi-threaded `int8` quantization.
2. Even on an ordinary laptop CPU, Insightron typically transcribes 2x to 3x faster than real-time (a 30-minute recording takes ~10–12 minutes).

---

## ❓ Frequently Asked Questions (FAQ)

### Can I use Insightron completely without an internet connection?
**Yes.** Once your preferred Whisper model is downloaded on first launch (around 150 MB for `tiny` up to 1.5 GB for `medium`), Insightron runs 100% offline. You can transcribe recordings on an airplane, in remote areas, or in secure offline environments.

### Which audio and video file formats can I transcribe?
Insightron supports virtually all audio and video formats via FFmpeg:
* **Audio**: `.mp3`, `.wav`, `.m4a`, `.flac`, `.aac`, `.ogg`, `.wma`, `.opus`
* **Video**: `.mp4`, `.mkv`, `.mov`, `.avi`, `.webm` (Insightron automatically extracts the audio track).

### Why does the first transcription take longer to begin?
When you use a model for the first time (e.g., `medium`), Insightron automatically downloads the AI weights from Hugging Face and caches them locally on your disk. Subsequent transcriptions begin immediately without downloading anything.

### Is my audio private?
**Absolutely.** Unlike cloud transcription services (such as Otter.ai, Google Cloud Speech, or OpenAI's API), Insightron processes 100% of your audio locally on your machine. Your audio never leaves your computer, and no analytics or tracking data is collected.

### How do I transcribe speech in languages other than English?
In the **Language** dropdown, select your language (e.g., Spanish, French, German, Japanese, Chinese, Tamil, Hindi, etc.) or select **Auto-Detect**. Whisper will automatically transcribe in that language.

---

## 🆘 Troubleshooting Common Issues

| Issue | Cause | Solution |
| :--- | :--- | :--- |
| **"FFmpeg not found" error** | FFmpeg is not installed or not in system PATH | Install FFmpeg using `winget install Gyan.FFmpeg` (Windows) or `brew install ffmpeg` (macOS), then restart the app. |
| **App feels slow during transcription** | Model selected is too large for your CPU | Switch to a faster model such as **`small`**, **`base`**, or **`distil-medium.en`**. |
| **"Out of Memory" (CUDA OOM)** | GPU VRAM is full | Switch the compute type in settings from `float16` to `int8`, or choose a smaller model like `small` or `medium`. |
| **No audio detected from microphone** | Wrong recording device selected | Open the Real-Time tab, click the microphone dropdown, and verify your active headset or microphone is selected. |
| **Accents or specialized terms misheard** | Model lacks context | Select the **`large-v3`** model, which has the highest phonetic accuracy across global accents and specialized jargon. |

---

*Need help or want to request a new feature? Visit our [Community Discussions](https://github.com/shanmugavedhan/Insightron/discussions) or open an issue on our [Issue Tracker](https://github.com/shanmugavedhan/Insightron/issues).*
