use anyhow::{Context, Result};
use hound::{WavReader, WavSpec, WavWriter};
use std::fs::File;
use std::io::BufReader;
use std::path::Path;

#[derive(Debug, Clone)]
pub struct AudioBuffer {
    pub samples: Vec<f32>,
    pub sample_rate: u32,
    pub channels: u16,
}

impl AudioBuffer {
    pub fn new(samples: Vec<f32>, sample_rate: u32, channels: u16) -> Self {
        Self {
            samples,
            sample_rate,
            channels,
        }
    }

    pub fn duration_seconds(&self) -> f64 {
        if self.sample_rate == 0 || self.channels == 0 {
            0.0
        } else {
            (self.samples.len() as f64) / (self.sample_rate as f64 * self.channels as f64)
        }
    }
}

pub struct AudioPreprocessor;

impl AudioPreprocessor {
    /// Loads a WAV file into a normalized floating point audio buffer.
    pub fn load_wav<P: AsRef<Path>>(path: P) -> Result<AudioBuffer> {
        let file = File::open(path.as_ref())
            .with_context(|| format!("Failed to open audio file {:?}", path.as_ref()))?;
        let reader = BufReader::new(file);
        let mut wav_reader = WavReader::new(reader)
            .with_context(|| format!("Failed to decode WAV file {:?}", path.as_ref()))?;

        let spec = wav_reader.spec();
        let samples: Vec<f32> = match spec.sample_format {
            hound::SampleFormat::Float => wav_reader.samples::<f32>().map(|s| s.unwrap_or(0.0)).collect(),
            hound::SampleFormat::Int => {
                let max_val = (1i64 << (spec.bits_per_sample - 1)) as f32;
                wav_reader
                    .samples::<i32>()
                    .map(|s| (s.unwrap_or(0) as f32) / max_val)
                    .collect()
            }
        };

        Ok(AudioBuffer::new(samples, spec.sample_rate, spec.channels))
    }

    /// Converts multi-channel audio to mono by averaging channels.
    pub fn to_mono(buffer: &AudioBuffer) -> AudioBuffer {
        if buffer.channels <= 1 {
            return buffer.clone();
        }

        let num_frames = buffer.samples.len() / (buffer.channels as usize);
        let mut mono_samples = Vec::with_capacity(num_frames);

        for frame_idx in 0..num_frames {
            let mut sum = 0.0f32;
            for ch in 0..buffer.channels as usize {
                sum += buffer.samples[frame_idx * (buffer.channels as usize) + ch];
            }
            mono_samples.push(sum / (buffer.channels as f32));
        }

        AudioBuffer::new(mono_samples, buffer.sample_rate, 1)
    }

    /// Peak normalizes audio buffer so the highest peak reaches target (default 0.95).
    pub fn peak_normalize(buffer: &mut AudioBuffer, target_peak: f32) {
        let current_max = buffer
            .samples
            .iter()
            .map(|s| s.abs())
            .fold(0.0f32, |acc, val| acc.max(val));

        if current_max > 1e-6 {
            let gain = target_peak / current_max;
            for sample in &mut buffer.samples {
                *sample *= gain;
            }
        }
    }

    /// Trims leading and trailing silence based on energy threshold.
    pub fn trim_silence(buffer: &AudioBuffer, threshold: f32) -> AudioBuffer {
        let first = buffer.samples.iter().position(|&s| s.abs() >= threshold);
        let last = buffer.samples.iter().rposition(|&s| s.abs() >= threshold);

        match (first, last) {
            (Some(start), Some(end)) if start <= end => {
                let trimmed = buffer.samples[start..=end].to_vec();
                AudioBuffer::new(trimmed, buffer.sample_rate, buffer.channels)
            }
            _ => buffer.clone(),
        }
    }

    /// Saves an audio buffer back to a WAV file.
    pub fn save_wav<P: AsRef<Path>>(buffer: &AudioBuffer, path: P) -> Result<()> {
        let spec = WavSpec {
            channels: buffer.channels,
            sample_rate: buffer.sample_rate,
            bits_per_sample: 16,
            sample_format: hound::SampleFormat::Int,
        };

        let mut writer = WavWriter::create(path.as_ref(), spec)
            .with_context(|| format!("Failed to create WAV writer at {:?}", path.as_ref()))?;

        for &sample in &buffer.samples {
            let clamped = sample.clamp(-1.0, 1.0);
            let int_sample = (clamped * 32767.0) as i16;
            writer.write_sample(int_sample)?;
        }

        writer.finalize()?;
        Ok(())
    }
}
