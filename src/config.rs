use anyhow::{Context, Result};
use serde::{Deserialize, Serialize};
use std::fs;
use std::path::{Path, PathBuf};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelDecodeConfig {
    #[serde(default = "default_beam_size")]
    pub beam_size: usize,
    #[serde(default = "default_best_of")]
    pub best_of: usize,
    #[serde(default = "default_temperatures")]
    pub temperature: Vec<f32>,
    #[serde(default = "default_true")]
    pub condition_on_previous_text: bool,
    #[serde(default = "default_compression_ratio")]
    pub compression_ratio_threshold: f32,
    #[serde(default = "default_log_prob")]
    pub log_prob_threshold: f32,
    #[serde(default = "default_no_speech")]
    pub no_speech_threshold: f32,
    #[serde(default = "default_true")]
    pub word_timestamps: bool,
    #[serde(default)]
    pub initial_prompt: String,
}

impl Default for ModelDecodeConfig {
    fn default() -> Self {
        Self {
            beam_size: 5,
            best_of: 5,
            temperature: vec![0.0, 0.2, 0.4, 0.6, 0.8, 1.0],
            condition_on_previous_text: true,
            compression_ratio_threshold: 2.4,
            log_prob_threshold: -1.0,
            no_speech_threshold: 0.6,
            word_timestamps: true,
            initial_prompt: String::new(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ModelConfig {
    #[serde(default = "default_model_name")]
    pub name: String,
    #[serde(default = "default_compute_type")]
    pub compute_type: String,
    #[serde(default = "default_device")]
    pub device: String,
    #[serde(default = "default_quality_mode")]
    pub quality_mode: String,
    #[serde(default = "default_true")]
    pub enable_vad: bool,
    #[serde(default = "default_true")]
    pub enable_retry: bool,
    #[serde(default = "default_max_retries")]
    pub max_retries: u32,
    #[serde(default)]
    pub adaptive_vad: bool,
    #[serde(default = "default_one")]
    pub batch_size: usize,
    #[serde(default = "default_true")]
    pub enable_warmup: bool,
    #[serde(default = "default_true")]
    pub enable_dynamic_beam: bool,
    #[serde(default)]
    pub decode: ModelDecodeConfig,
}

impl Default for ModelConfig {
    fn default() -> Self {
        Self {
            name: "medium".to_string(),
            compute_type: "int8".to_string(),
            device: "auto".to_string(),
            quality_mode: "balanced".to_string(),
            enable_vad: true,
            enable_retry: true,
            max_retries: 2,
            adaptive_vad: false,
            batch_size: 1,
            enable_warmup: true,
            enable_dynamic_beam: true,
            decode: ModelDecodeConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct NoiseReductionConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_true")]
    pub stationary: bool,
    #[serde(default = "default_prop_decrease")]
    pub prop_decrease: f32,
}

impl Default for NoiseReductionConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            stationary: true,
            prop_decrease: 0.75,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LoudnessConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default = "default_target_lufs")]
    pub target_lufs: f32,
}

impl Default for LoudnessConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            target_lufs: -23.0,
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct AudioPreprocessConfig {
    #[serde(default = "default_true")]
    pub enabled: bool,
    #[serde(default)]
    pub noise_reduction: NoiseReductionConfig,
    #[serde(default)]
    pub loudness: LoudnessConfig,
}

impl Default for AudioPreprocessConfig {
    fn default() -> Self {
        Self {
            enabled: true,
            noise_reduction: NoiseReductionConfig::default(),
            loudness: LoudnessConfig::default(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PostProcessingConfig {
    #[serde(default = "default_formatting_profile")]
    pub formatting_profile: String,
}

impl Default for PostProcessingConfig {
    fn default() -> Self {
        Self {
            formatting_profile: "thinking_session".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptionConfig {
    #[serde(default = "default_merge_threshold")]
    pub segment_merge_threshold: f32,
    #[serde(default = "default_true")]
    pub enable_audio_preprocessing: bool,
    #[serde(default = "default_min_confidence")]
    pub min_confidence: f32,
    #[serde(default = "default_filename_template")]
    pub filename_template: String,
}

impl Default for TranscriptionConfig {
    fn default() -> Self {
        Self {
            segment_merge_threshold: -0.5,
            enable_audio_preprocessing: true,
            min_confidence: -1.0,
            filename_template: "{stem}_transcription.md".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct RuntimeConfig {
    #[serde(default = "default_worker_count")]
    pub worker_count: usize,
    #[serde(default = "default_transcription_folder")]
    pub transcription_folder: String,
    #[serde(default = "default_processed_folder")]
    pub processed_audio_folder: String,
}

impl Default for RuntimeConfig {
    fn default() -> Self {
        Self {
            worker_count: 1,
            transcription_folder: "transcriptions".to_string(),
            processed_audio_folder: "processed_audio".to_string(),
        }
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ReportConfig {
    #[serde(default = "default_report_style")]
    pub style: String,
}

impl Default for ReportConfig {
    fn default() -> Self {
        Self {
            style: "classic".to_string(),
        }
    }
}

/// Root Insightron Configuration
#[derive(Debug, Clone, Serialize, Deserialize, Default)]
pub struct AppConfig {
    #[serde(default)]
    pub model: ModelConfig,
    #[serde(default)]
    pub audio_preprocess: AudioPreprocessConfig,
    #[serde(default)]
    pub post_processing: PostProcessingConfig,
    #[serde(default)]
    pub transcription: TranscriptionConfig,
    #[serde(default)]
    pub runtime: RuntimeConfig,
    #[serde(default)]
    pub report: ReportConfig,
}

impl AppConfig {
    /// Load from a TOML file path, falling back to default if not found.
    pub fn load_from_file<P: AsRef<Path>>(path: P) -> Result<Self> {
        let content = fs::read_to_string(path.as_ref())
            .with_context(|| format!("Failed to read config from {:?}", path.as_ref()))?;
        let config: AppConfig = toml::from_str(&content)
            .with_context(|| format!("Failed to parse TOML from {:?}", path.as_ref()))?;
        Ok(config)
    }

    /// Load config looking in standard locations (current dir, XDG / AppData).
    pub fn load() -> Self {
        let local_path = PathBuf::from("config.toml");
        if local_path.exists() {
            if let Ok(cfg) = Self::load_from_file(&local_path) {
                return cfg;
            }
        }
        Self::default()
    }
}

// Helpers for serde defaults
fn default_true() -> bool { true }
fn default_one() -> usize { 1 }
fn default_beam_size() -> usize { 5 }
fn default_best_of() -> usize { 5 }
fn default_temperatures() -> Vec<f32> { vec![0.0, 0.2, 0.4, 0.6, 0.8, 1.0] }
fn default_compression_ratio() -> f32 { 2.4 }
fn default_log_prob() -> f32 { -1.0 }
fn default_no_speech() -> f32 { 0.6 }
fn default_model_name() -> String { "medium".to_string() }
fn default_compute_type() -> String { "int8".to_string() }
fn default_device() -> String { "auto".to_string() }
fn default_quality_mode() -> String { "balanced".to_string() }
fn default_max_retries() -> u32 { 2 }
fn default_prop_decrease() -> f32 { 0.75 }
fn default_target_lufs() -> f32 { -23.0 }
fn default_formatting_profile() -> String { "thinking_session".to_string() }
fn default_merge_threshold() -> f32 { -0.5 }
fn default_min_confidence() -> f32 { -1.0 }
fn default_filename_template() -> String { "{stem}_transcription.md".to_string() }
fn default_worker_count() -> usize { 1 }
fn default_transcription_folder() -> String { "transcriptions".to_string() }
fn default_processed_folder() -> String { "processed_audio".to_string() }
fn default_report_style() -> String { "classic".to_string() }
