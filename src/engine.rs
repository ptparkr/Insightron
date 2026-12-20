use anyhow::{anyhow, bail, Context, Result};
use serde::{Deserialize, Serialize};
use std::collections::HashMap;
use std::env;
use std::fs;
use std::io::{BufRead, BufReader, Write};
use std::path::{Path, PathBuf};
use std::process::{Command, Stdio};

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Word {
    pub word: String,
    pub start: f64,
    pub end: f64,
    pub probability: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize, PartialEq)]
pub struct Segment {
    pub id: usize,
    pub start: f64,
    pub end: f64,
    pub text: String,
    #[serde(default)]
    pub words: Vec<Word>,
    #[serde(default)]
    pub avg_logprob: f64,
    #[serde(default)]
    pub no_speech_prob: f64,
    #[serde(default)]
    pub compression_ratio: f64,
    #[serde(default)]
    pub speaker: Option<String>,
}

impl Segment {
    pub fn new(id: usize, start: f64, end: f64, text: &str) -> Self {
        Self {
            id,
            start,
            end,
            text: text.to_string(),
            words: Vec::new(),
            avg_logprob: -0.2,
            no_speech_prob: 0.01,
            compression_ratio: 1.2,
            speaker: None,
        }
    }

    pub fn with_logprob(mut self, logprob: f64) -> Self {
        self.avg_logprob = logprob;
        self
    }

    pub fn with_speaker(mut self, speaker: &str) -> Self {
        self.speaker = Some(speaker.to_string());
        self
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptionResult {
    pub audio_path: String,
    pub duration_seconds: f64,
    pub language: String,
    pub segments: Vec<Segment>,
    pub model_name: String,
    pub backend: String,
}

pub trait TranscriptionEngine: Send + Sync {
    fn transcribe_file(&self, audio_path: &str, language: Option<&str>) -> Result<TranscriptionResult>;
}

/// Configuration for the local faster-whisper (CTranslate2) engine.
#[derive(Debug, Clone)]
pub struct EngineOptions {
    pub model_name: String,
    pub device: String,
    pub compute_type: String,
    pub beam_size: usize,
    pub enable_vad: bool,
    pub word_timestamps: bool,
    pub local_only: bool,
    pub python_path: Option<PathBuf>,
}

impl Default for EngineOptions {
    fn default() -> Self {
        Self {
            model_name: "medium".to_string(),
            device: "auto".to_string(),
            compute_type: "auto".to_string(),
            beam_size: 5,
            enable_vad: true,
            word_timestamps: true,
            local_only: false,
            python_path: None,
        }
    }
}

/// Status of a faster-whisper model in the local HuggingFace cache.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum ModelCacheStatus {
    LocalDir { path: PathBuf },
    Ready { path: PathBuf, size_bytes: u64 },
    Incomplete { cache_dir: PathBuf, incomplete_files: usize, incomplete_bytes: u64 },
    Missing { repo_id: String },
}

/// Environment diagnostics for the faster-whisper runtime.
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeDiagnostics {
    pub python_path: String,
    pub faster_whisper_version: Option<String>,
    pub ctranslate2_version: Option<String>,
    pub cuda_device_count: usize,
    pub cuda_compute_types: Vec<String>,
    pub cublas_available: bool,
    pub ffmpeg_path: Option<String>,
}

/// Map shorthand Whisper model names to HuggingFace CTranslate2 repo IDs.
pub fn resolve_hf_repo_id(model_name: &str) -> String {
    let trimmed = model_name.trim();
    if trimmed.contains('/') {
        if let Some(stripped) = trimmed.strip_prefix("openai/whisper-") {
            return format!("Systran/faster-whisper-{}", stripped);
        }
        return trimmed.to_string();
    }
    match trimmed {
        "distil-large-v2" => "Systran/faster-distil-whisper-large-v2".to_string(),
        "distil-large-v3" => "Systran/faster-distil-whisper-large-v3".to_string(),
        "distil-medium.en" => "Systran/faster-distil-whisper-medium.en".to_string(),
        "distil-small.en" => "Systran/faster-distil-whisper-small.en".to_string(),
        "large-v3-turbo" | "turbo" => "mobiuslabsgmbh/faster-whisper-large-v3-turbo".to_string(),
        other => format!("Systran/faster-whisper-{}", other),
    }
}

/// Resolve the HuggingFace hub cache directory on this system.
pub fn hf_hub_cache_dir() -> Option<PathBuf> {
    if let Ok(hub_cache) = env::var("HUGGINGFACE_HUB_CACHE") {
        if !hub_cache.trim().is_empty() {
            return Some(PathBuf::from(hub_cache));
        }
    }
    if let Ok(hf_home) = env::var("HF_HOME") {
        if !hf_home.trim().is_empty() {
            return Some(PathBuf::from(hf_home).join("hub"));
        }
    }
    if let Ok(user_profile) = env::var("USERPROFILE") {
        return Some(PathBuf::from(user_profile).join(".cache").join("huggingface").join("hub"));
    }
    if let Ok(home) = env::var("HOME") {
        return Some(PathBuf::from(home).join(".cache").join("huggingface").join("hub"));
    }
    None
}

/// Check whether a faster-whisper model is ready, incomplete, or missing in local cache.
pub fn check_hf_model_cache(model_name: &str) -> ModelCacheStatus {
    let as_path = Path::new(model_name);
    if as_path.is_dir() && as_path.join("model.bin").is_file() {
        return ModelCacheStatus::LocalDir {
            path: as_path.to_path_buf(),
        };
    }

    let repo_id = resolve_hf_repo_id(model_name);
    let Some(hub_dir) = hf_hub_cache_dir() else {
        return ModelCacheStatus::Missing { repo_id };
    };

    check_hf_model_cache_in(&hub_dir, model_name)
}

/// Same as `check_hf_model_cache` but scoped to a specific hub cache directory (testable).
pub fn check_hf_model_cache_in(hub_dir: &Path, model_name: &str) -> ModelCacheStatus {
    let repo_id = resolve_hf_repo_id(model_name);
    let repo_folder = format!("models--{}", repo_id.replace('/', "--"));
    let model_dir = hub_dir.join(repo_folder);
    if !model_dir.is_dir() {
        return ModelCacheStatus::Missing { repo_id };
    }

    // Check snapshots/*/model.bin
    let snapshots_dir = model_dir.join("snapshots");
    if let Ok(entries) = fs::read_dir(&snapshots_dir) {
        for entry in entries.flatten() {
            let candidate = entry.path().join("model.bin");
            if let Ok(meta) = fs::metadata(&candidate) {
                if meta.is_file() && meta.len() > 0 {
                    return ModelCacheStatus::Ready {
                        path: entry.path(),
                        size_bytes: meta.len(),
                    };
                }
            }
        }
    }

    // Detect leftover .incomplete blobs from interrupted downloads
    let blobs_dir = model_dir.join("blobs");
    let mut incomplete_files = 0usize;
    let mut incomplete_bytes = 0u64;
    if let Ok(entries) = fs::read_dir(&blobs_dir) {
        for entry in entries.flatten() {
            let name = entry.file_name().to_string_lossy().to_string();
            if name.ends_with(".incomplete") {
                incomplete_files += 1;
                if let Ok(meta) = entry.metadata() {
                    incomplete_bytes += meta.len();
                }
            }
        }
    }

    if incomplete_files > 0 {
        ModelCacheStatus::Incomplete {
            cache_dir: model_dir,
            incomplete_files,
            incomplete_bytes,
        }
    } else {
        ModelCacheStatus::Missing { repo_id }
    }
}

/// Locate a Python interpreter, preferring the project's virtual environment.
pub fn find_python_executable(explicit: Option<&Path>) -> Option<PathBuf> {
    if let Some(path) = explicit {
        if path.is_file() {
            return Some(path.to_path_buf());
        }
        return None;
    }

    if let Ok(env_py) = env::var("INSIGHTRON_PYTHON") {
        let p = PathBuf::from(env_py);
        if p.is_file() {
            return Some(p);
        }
    }

    let mut candidates: Vec<PathBuf> = Vec::new();
    let venv_rel = if cfg!(windows) {
        Path::new(".venv").join("Scripts").join("python.exe")
    } else {
        Path::new(".venv").join("bin").join("python")
    };

    if let Ok(cwd) = env::current_dir() {
        candidates.push(cwd.join(&venv_rel));
    }

    if let Ok(exe_path) = env::current_exe() {
        let mut dir = exe_path.parent();
        for _ in 0..4 {
            if let Some(d) = dir {
                candidates.push(d.join(&venv_rel));
                dir = d.parent();
            }
        }
    }

    for candidate in candidates {
        if candidate.is_file() {
            return Some(candidate);
        }
    }

    // Fallback to PATH
    for name in if cfg!(windows) {
        vec!["python", "python3"]
    } else {
        vec!["python3", "python"]
    } {
        if let Ok(output) = Command::new(name)
            .arg("--version")
            .stdout(Stdio::null())
            .stderr(Stdio::null())
            .status()
        {
            if output.success() {
                return Some(PathBuf::from(name));
            }
        }
    }

    None
}

/// Check whether ffmpeg is available on PATH.
pub fn find_ffmpeg() -> Option<String> {
    let checker = if cfg!(windows) { "where" } else { "which" };
    let output = Command::new(checker).arg("ffmpeg").output().ok()?;
    if output.status.success() {
        let stdout = String::from_utf8_lossy(&output.stdout);
        stdout.lines().next().map(|s| s.trim().to_string()).filter(|s| !s.is_empty())
    } else {
        None
    }
}

/// Probe the Python faster-whisper + CTranslate2 + CUDA runtime environment.
pub fn probe_runtime(explicit_python: Option<&Path>) -> Result<RuntimeDiagnostics> {
    let python = find_python_executable(explicit_python)
        .ok_or_else(|| anyhow!("No Python interpreter found. Create a .venv or pass --python."))?;

    let probe_script = r#"
import json, os, sys
from pathlib import Path

# Register pip-installed NVIDIA DLL directories if present (Windows CUDA support)
if hasattr(os, "add_dll_directory"):
    for p in sys.path:
        nvidia_dir = Path(p) / "nvidia"
        if nvidia_dir.is_dir():
            for bin_dir in nvidia_dir.glob("*/bin"):
                try:
                    os.add_dll_directory(str(bin_dir))
                except OSError:
                    pass

fw_ver = None
ct2_ver = None
cuda_count = 0
cuda_types = []
cublas_ok = False

try:
    import faster_whisper
    fw_ver = getattr(faster_whisper, "__version__", "installed")
except Exception:
    pass

try:
    import ctranslate2
    ct2_ver = getattr(ctranslate2, "__version__", "installed")
    cuda_count = int(ctranslate2.get_cuda_device_count())
    if cuda_count > 0:
        cuda_types = sorted(list(ctranslate2.get_supported_compute_types("cuda")))
except Exception:
    pass

if os.name == "nt":
    from ctypes import WinDLL
    try:
        WinDLL("cublas64_12.dll")
        cublas_ok = True
    except OSError:
        cublas_ok = False
else:
    cublas_ok = cuda_count > 0

print(json.dumps({
    "faster_whisper_version": fw_ver,
    "ctranslate2_version": ct2_ver,
    "cuda_device_count": cuda_count,
    "cuda_compute_types": cuda_types,
    "cublas_available": cublas_ok,
}))
"#;

    let output = Command::new(&python)
        .arg("-c")
        .arg(probe_script)
        .output()
        .with_context(|| format!("Failed to execute Python probe using {:?}", python))?;

    if !output.status.success() {
        let stderr = String::from_utf8_lossy(&output.stderr);
        bail!("Python runtime probe failed: {}", stderr.trim());
    }

    let parsed: serde_json::Value = serde_json::from_slice(&output.stdout)
        .context("Failed to parse JSON output from runtime probe")?;

    Ok(RuntimeDiagnostics {
        python_path: python.display().to_string(),
        faster_whisper_version: parsed["faster_whisper_version"].as_str().map(str::to_string),
        ctranslate2_version: parsed["ctranslate2_version"].as_str().map(str::to_string),
        cuda_device_count: parsed["cuda_device_count"].as_u64().unwrap_or(0) as usize,
        cuda_compute_types: parsed["cuda_compute_types"]
            .as_array()
            .map(|arr| {
                arr.iter()
                    .filter_map(|v| v.as_str().map(str::to_string))
                    .collect()
            })
            .unwrap_or_default(),
        cublas_available: parsed["cublas_available"].as_bool().unwrap_or(false),
        ffmpeg_path: find_ffmpeg(),
    })
}

const WORKER_SCRIPT: &str = r#"
import json, os, sys, time
from pathlib import Path

# Register pip-installed NVIDIA DLL directories on Windows so CTranslate2 can find cuBLAS/cuDNN
if hasattr(os, "add_dll_directory"):
    for p in sys.path:
        nvidia_dir = Path(p) / "nvidia"
        if nvidia_dir.is_dir():
            for bin_dir in nvidia_dir.glob("*/bin"):
                try:
                    os.add_dll_directory(str(bin_dir))
                    os.environ["PATH"] = str(bin_dir) + os.pathsep + os.environ.get("PATH", "")
                except OSError:
                    pass

def log(msg):
    sys.stderr.write(msg + "\n")
    sys.stderr.flush()

def has_cublas():
    if os.name != "nt":
        return True
    from ctypes import WinDLL
    try:
        WinDLL("cublas64_12.dll")
        return True
    except OSError:
        return False

def resolve_device_and_compute(req_device, req_compute):
    import ctranslate2
    cuda_count = 0
    try:
        cuda_count = int(ctranslate2.get_cuda_device_count())
    except Exception:
        cuda_count = 0

    if req_device == "auto":
        if cuda_count > 0 and has_cublas():
            device = "cuda"
        else:
            if cuda_count > 0 and not has_cublas():
                log("[insightron] GPU detected but cublas64_12.dll is missing; using CPU (int8). Install nvidia-cublas-cu12 for CUDA acceleration.")
            device = "cpu"
    else:
        device = req_device

    if req_compute == "auto":
        if device == "cuda":
            try:
                supported = set(ctranslate2.get_supported_compute_types("cuda"))
                if "int8_float16" in supported:
                    compute_type = "int8_float16"
                elif "float16" in supported:
                    compute_type = "float16"
                else:
                    compute_type = "int8"
            except Exception:
                compute_type = "float16"
        else:
            compute_type = "int8"
    else:
        compute_type = req_compute

    return device, compute_type

def load_model(cfg):
    import faster_whisper
    from faster_whisper import WhisperModel
    import ctranslate2

    model_name = cfg["model_name"]
    if model_name.startswith("openai/whisper-"):
        model_name = model_name.replace("openai/whisper-", "")

    local_only = bool(cfg.get("local_only", False))
    device, compute_type = resolve_device_and_compute(
        cfg.get("device", "auto"),
        cfg.get("compute_type", "auto"),
    )

    def try_load(dev, ctype, lfo):
        return WhisperModel(
            model_name,
            device=dev,
            compute_type=ctype,
            local_files_only=lfo,
        )

    t0 = time.time()
    # Always try local cache first to avoid slow HuggingFace network checks
    try:
        log(f"[insightron] Loading model '{model_name}' from local cache ({device}/{compute_type})...")
        model = try_load(device, compute_type, True)
    except Exception as cache_err:
        if local_only:
            raise RuntimeError(
                f"Model '{model_name}' is not completely cached locally (--local-only set): {cache_err}"
            )
        log(f"[insightron] Local cache miss or incomplete for '{model_name}'. Downloading model (first time only)...")
        try:
            model = try_load(device, compute_type, False)
        except Exception as gpu_err:
            if device == "cuda":
                log(f"[insightron] CUDA load failed ({gpu_err}); falling back to CPU (int8)...")
                device, compute_type = "cpu", "int8"
                model = try_load(device, compute_type, False)
            else:
                raise

    elapsed = time.time() - t0
    fw_ver = getattr(faster_whisper, "__version__", "unknown")
    ct2_ver = getattr(ctranslate2, "__version__", "unknown")
    backend = f"faster-whisper {fw_ver} (ctranslate2 {ct2_ver}, {device}/{compute_type})"
    log(f"[insightron] Ready: {backend} loaded in {elapsed:.2f}s")
    return model, backend, device, compute_type

def main():
    config_raw = sys.stdin.readline()
    if not config_raw:
        sys.exit(1)
    cfg = json.loads(config_raw)

    try:
        model, backend, device, compute_type = load_model(cfg)
    except Exception as e:
        print(json.dumps({"type": "error", "error": str(e)}), flush=True)
        sys.exit(1)

    if cfg.get("download_only", False):
        print(json.dumps({
            "type": "ready",
            "backend": backend,
            "device": device,
            "compute_type": compute_type,
        }), flush=True)
        return

    print(json.dumps({
        "type": "ready",
        "backend": backend,
        "device": device,
        "compute_type": compute_type,
    }), flush=True)

    beam_size = int(cfg.get("beam_size", 5))
    enable_vad = bool(cfg.get("enable_vad", True))
    word_timestamps = bool(cfg.get("word_timestamps", True))
    model_name = cfg["model_name"]

    for line in sys.stdin:
        line = line.strip()
        if not line:
            continue
        req = json.loads(line)
        if req.get("cmd") == "quit":
            break

        audio_path = req["audio_path"]
        language = req.get("language")
        try:
            kwargs = {
                "language": language,
                "beam_size": beam_size,
                "vad_filter": enable_vad,
                "word_timestamps": word_timestamps,
            }
            if enable_vad:
                kwargs["vad_parameters"] = {
                    "threshold": 0.5,
                    "min_speech_duration_ms": 250,
                    "min_silence_duration_ms": 1500,
                    "speech_pad_ms": 300,
                }

            segments_iter, info = model.transcribe(audio_path, **kwargs)
            segments = []
            for idx, seg in enumerate(segments_iter):
                words = []
                if getattr(seg, "words", None):
                    for w in seg.words:
                        words.append({
                            "word": w.word,
                            "start": float(w.start),
                            "end": float(w.end),
                            "probability": float(w.probability),
                        })
                segments.append({
                    "id": idx,
                    "start": float(seg.start),
                    "end": float(seg.end),
                    "text": seg.text.strip(),
                    "words": words,
                    "avg_logprob": float(getattr(seg, "avg_logprob", -0.2)),
                    "no_speech_prob": float(getattr(seg, "no_speech_prob", 0.0)),
                    "compression_ratio": float(getattr(seg, "compression_ratio", 1.0)),
                    "speaker": None,
                })

            result = {
                "audio_path": audio_path,
                "duration_seconds": float(getattr(info, "duration", 0.0)),
                "language": str(getattr(info, "language", language or "en")),
                "segments": segments,
                "model_name": model_name,
                "backend": backend,
            }
            print(json.dumps({"type": "result", "result": result}), flush=True)
        except Exception as e:
            print(json.dumps({
                "type": "file_error",
                "audio_path": audio_path,
                "error": str(e),
            }), flush=True)

if __name__ == "__main__":
    main()
"#;

/// Local faster-whisper engine powered by CTranslate2 (supports CUDA GPU and CPU INT8).
/// Loads the model once per call/batch, prefers the local HuggingFace cache to skip
/// slow network checks, and streams real transcription results back over JSON Lines.
pub struct FasterWhisperEngine {
    options: EngineOptions,
    python_path: PathBuf,
}

impl FasterWhisperEngine {
    pub fn new(options: EngineOptions) -> Result<Self> {
        let python_path = find_python_executable(options.python_path.as_deref())
            .ok_or_else(|| {
                anyhow!(
                    "Python interpreter not found. Ensure .venv exists or pass --python <path>, or use --offline for mock testing."
                )
            })?;
        Ok(Self {
            options,
            python_path,
        })
    }

    pub fn python_path(&self) -> &Path {
        &self.python_path
    }

    fn worker_config_json(&self, download_only: bool) -> serde_json::Value {
        serde_json::json!({
            "model_name": self.options.model_name,
            "device": self.options.device,
            "compute_type": self.options.compute_type,
            "beam_size": self.options.beam_size,
            "enable_vad": self.options.enable_vad,
            "word_timestamps": self.options.word_timestamps,
            "local_only": self.options.local_only,
            "download_only": download_only,
        })
    }

    /// Ensure the model is downloaded/loadable in the local cache without transcribing a file.
    pub fn ensure_model_ready(&self) -> Result<String> {
        let mut child = Command::new(&self.python_path)
            .arg("-u")
            .arg("-c")
            .arg(WORKER_SCRIPT)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .with_context(|| format!("Failed to spawn faster-whisper worker via {:?}", self.python_path))?;

        let mut stdin = child.stdin.take().context("Failed to open worker stdin")?;
        let stdout = child.stdout.take().context("Failed to open worker stdout")?;

        writeln!(stdin, "{}", self.worker_config_json(true))?;
        stdin.flush()?;
        drop(stdin);

        let reader = BufReader::new(stdout);
        let mut backend = None;
        let mut worker_err = None;

        for line in reader.lines() {
            let line = line?;
            if line.trim().is_empty() {
                continue;
            }
            let msg: serde_json::Value = serde_json::from_str(&line)
                .with_context(|| format!("Unexpected worker output: {}", line))?;
            match msg["type"].as_str() {
                Some("ready") => {
                    backend = msg["backend"].as_str().map(str::to_string);
                }
                Some("error") => {
                    worker_err = msg["error"].as_str().map(str::to_string);
                }
                _ => {}
            }
        }

        let status = child.wait()?;
        if let Some(err) = worker_err {
            bail!("{}", err);
        }
        if !status.success() {
            bail!("faster-whisper worker exited with status {}", status);
        }

        Ok(backend.unwrap_or_else(|| "faster-whisper".to_string()))
    }

    /// Transcribe one or more files in a single worker process so the model is loaded only once.
    pub fn transcribe_batch_files(
        &self,
        files: &[PathBuf],
        language: Option<&str>,
    ) -> Result<HashMap<PathBuf, Result<TranscriptionResult>>> {
        let mut outcomes: HashMap<PathBuf, Result<TranscriptionResult>> = HashMap::new();
        if files.is_empty() {
            return Ok(outcomes);
        }

        let mut child = Command::new(&self.python_path)
            .arg("-u")
            .arg("-c")
            .arg(WORKER_SCRIPT)
            .stdin(Stdio::piped())
            .stdout(Stdio::piped())
            .stderr(Stdio::inherit())
            .spawn()
            .with_context(|| format!("Failed to spawn faster-whisper worker via {:?}", self.python_path))?;

        let mut stdin = child.stdin.take().context("Failed to open worker stdin")?;
        let stdout = child.stdout.take().context("Failed to open worker stdout")?;
        let mut reader = BufReader::new(stdout);

        writeln!(stdin, "{}", self.worker_config_json(false))?;
        stdin.flush()?;

        // Wait for ready message
        let ready_line = read_next_nonempty_line(&mut reader)?
            .ok_or_else(|| anyhow!("faster-whisper worker exited before becoming ready"))?;
        let ready_msg: serde_json::Value = serde_json::from_str(&ready_line)
            .with_context(|| format!("Unexpected worker handshake: {}", ready_line))?;
        if ready_msg["type"].as_str() == Some("error") {
            let _ = child.wait();
            bail!("{}", ready_msg["error"].as_str().unwrap_or("Unknown model load error"));
        }

        for file in files {
            let req = serde_json::json!({
                "audio_path": file.to_string_lossy(),
                "language": language,
            });
            writeln!(stdin, "{}", req)?;
            stdin.flush()?;

            let resp_line = read_next_nonempty_line(&mut reader)?
                .ok_or_else(|| anyhow!("Worker exited unexpectedly while transcribing {:?}", file))?;
            let resp: serde_json::Value = serde_json::from_str(&resp_line)
                .with_context(|| format!("Unexpected worker response: {}", resp_line))?;

            match resp["type"].as_str() {
                Some("result") => {
                    let parsed: TranscriptionResult = serde_json::from_value(resp["result"].clone())
                        .context("Failed to deserialize transcription result")?;
                    outcomes.insert(file.clone(), Ok(parsed));
                }
                Some("file_error") => {
                    let err_msg = resp["error"].as_str().unwrap_or("Unknown transcription error");
                    outcomes.insert(file.clone(), Err(anyhow!("{}", err_msg)));
                }
                _ => {
                    outcomes.insert(file.clone(), Err(anyhow!("Unexpected worker message: {}", resp_line)));
                }
            }
        }

        let _ = writeln!(stdin, "{}", serde_json::json!({ "cmd": "quit" }));
        let _ = stdin.flush();
        drop(stdin);
        let _ = child.wait();

        Ok(outcomes)
    }
}

impl TranscriptionEngine for FasterWhisperEngine {
    fn transcribe_file(&self, audio_path: &str, language: Option<&str>) -> Result<TranscriptionResult> {
        let path = PathBuf::from(audio_path);
        let mut results = self.transcribe_batch_files(std::slice::from_ref(&path), language)?;
        results
            .remove(&path)
            .ok_or_else(|| anyhow!("No transcription result returned for {}", audio_path))?
    }
}

fn read_next_nonempty_line<R: BufRead>(reader: &mut R) -> Result<Option<String>> {
    let mut line = String::new();
    loop {
        line.clear();
        let bytes = reader.read_line(&mut line)?;
        if bytes == 0 {
            return Ok(None);
        }
        if !line.trim().is_empty() {
            return Ok(Some(line));
        }
    }
}

/// Offline / Mock Engine for fast deterministic testing and demos (does NOT run real ASR).
pub struct OfflineEngine {
    model_name: String,
}

impl OfflineEngine {
    pub fn new(model_name: &str) -> Self {
        Self {
            model_name: model_name.to_string(),
        }
    }
}

impl TranscriptionEngine for OfflineEngine {
    fn transcribe_file(&self, audio_path: &str, language: Option<&str>) -> Result<TranscriptionResult> {
        let lang = language.unwrap_or("en").to_string();
        let segments = vec![
            Segment::new(0, 0.0, 2.8, "Welcome to Insightron audio intelligence suite.")
                .with_speaker("Speaker 1")
                .with_logprob(-0.15),
            Segment::new(1, 3.0, 6.2, "We are demonstrating high performance transcription in Rust.")
                .with_speaker("Speaker 1")
                .with_logprob(-0.12),
            Segment::new(2, 6.5, 9.8, "The system delivers lightning fast processing with zero Python overhead.")
                .with_speaker("Speaker 2")
                .with_logprob(-0.08),
        ];

        Ok(TranscriptionResult {
            audio_path: audio_path.to_string(),
            duration_seconds: 9.8,
            language: lang,
            segments,
            model_name: self.model_name.clone(),
            backend: "Offline Mock Engine (no real ASR)".to_string(),
        })
    }
}
