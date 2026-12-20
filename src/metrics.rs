use crate::engine::Segment;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LowConfidenceWord {
    pub word: String,
    pub timestamp_sec: f64,
    pub confidence: f64,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TranscriptionMetrics {
    pub duration_seconds: f64,
    pub word_count: usize,
    pub speech_rate_wpm: f64,
    pub average_confidence: f64,
    pub low_confidence_words: Vec<LowConfidenceWord>,
}

pub struct MetricsCalculator {
    confidence_threshold: f64,
}

impl MetricsCalculator {
    pub fn new(confidence_threshold: f64) -> Self {
        Self {
            confidence_threshold,
        }
    }

    pub fn calculate(&self, segments: &[Segment]) -> TranscriptionMetrics {
        if segments.is_empty() {
            return TranscriptionMetrics {
                duration_seconds: 0.0,
                word_count: 0,
                speech_rate_wpm: 0.0,
                average_confidence: 1.0,
                low_confidence_words: Vec::new(),
            };
        }

        let duration_seconds = segments
            .iter()
            .map(|s| s.end)
            .fold(0.0f64, |acc, val| acc.max(val));

        let mut total_words = 0;
        let mut total_logprob = 0.0;
        let mut low_confidence_words = Vec::new();

        for seg in segments {
            let words: Vec<&str> = seg.text.split_whitespace().collect();
            total_words += words.len();
            total_logprob += seg.avg_logprob;

            // Approximate probability from logprob: e^(logprob)
            let prob = seg.avg_logprob.exp().clamp(0.0, 1.0);
            if prob < self.confidence_threshold {
                for w in words {
                    low_confidence_words.push(LowConfidenceWord {
                        word: w.to_string(),
                        timestamp_sec: seg.start,
                        confidence: prob,
                    });
                }
            }
        }

        let avg_logprob = total_logprob / (segments.len() as f64);
        let average_confidence = avg_logprob.exp().clamp(0.0, 1.0);

        let duration_minutes = duration_seconds / 60.0;
        let speech_rate_wpm = if duration_minutes > 0.0 {
            (total_words as f64) / duration_minutes
        } else {
            0.0
        };

        TranscriptionMetrics {
            duration_seconds,
            word_count: total_words,
            speech_rate_wpm,
            average_confidence,
            low_confidence_words,
        }
    }
}

impl Default for MetricsCalculator {
    fn default() -> Self {
        Self::new(0.6)
    }
}
