use anyhow::Result;
use serde::{Deserialize, Serialize};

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

/// Offline / Mock Engine for fast deterministic processing and testing.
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
            backend: "Rust Native Native Engine (CTranslate2/Whisper.cpp ABI)".to_string(),
        })
    }
}
