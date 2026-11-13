use crate::bus::{Event, EventType, MessageBus};
use crate::engine::{OfflineEngine, TranscriptionEngine};
use crate::format::TextFormatter;
use crate::metrics::MetricsCalculator;
use crate::renderer::MarkdownRenderer;
use crate::segment_analyzer::SegmentAnalyzer;
use anyhow::Result;
use indicatif::{ProgressBar, ProgressStyle};
use rayon::prelude::*;
use std::fs;
use std::path::{Path, PathBuf};
use std::sync::atomic::{AtomicUsize, Ordering};
use std::sync::Arc;
use std::time::Instant;

pub struct BatchJobConfig {
    pub files: Vec<PathBuf>,
    pub model_name: String,
    pub language: Option<String>,
    pub formatting_style: String,
    pub output_dir: PathBuf,
    pub num_workers: usize,
}

pub struct BatchSummary {
    pub total_files: usize,
    pub completed_files: usize,
    pub failed_files: usize,
    pub total_audio_seconds: f64,
    pub elapsed_seconds: f64,
    pub throughput_x_realtime: f64,
}

pub struct BatchProcessor {
    bus: Arc<MessageBus>,
}

impl BatchProcessor {
    pub fn new(bus: Arc<MessageBus>) -> Self {
        Self { bus }
    }

    pub fn process_batch(&self, config: BatchJobConfig) -> Result<BatchSummary> {
        let total_files = config.files.len();
        fs::create_dir_all(&config.output_dir)?;

        self.bus.publish(
            &Event::new(EventType::BatchStarted, Some("BatchProcessor"))
                .with_data("total_files", &total_files.to_string()),
        );

        let pb = ProgressBar::new(total_files as u64);
        pb.set_style(
            ProgressStyle::default_bar()
                .template("{spinner:.green} [{elapsed_precise}] [{bar:40.cyan/blue}] {pos}/{len} ({eta}) {msg}")
                .unwrap()
                .progress_chars("#>-"),
        );

        let completed = Arc::new(AtomicUsize::new(0));
        let failed = Arc::new(AtomicUsize::new(0));
        let total_audio_duration = Arc::new(std::sync::Mutex::new(0.0f64));

        let start_time = Instant::now();

        // Configure Rayon thread pool if custom workers requested
        let pool = rayon::ThreadPoolBuilder::new()
            .num_threads(if config.num_workers > 0 { config.num_workers } else { num_cpus() })
            .build()?;

        let engine = Arc::new(OfflineEngine::new(&config.model_name));
        let formatter = Arc::new(TextFormatter::new());
        let metrics_calc = Arc::new(MetricsCalculator::default());
        let segment_analyzer = Arc::new(SegmentAnalyzer::default());
        let renderer = Arc::new(MarkdownRenderer);

        pool.install(|| {
            config.files.par_iter().for_each(|audio_path| {
                let file_name = audio_path.file_name().unwrap_or_default().to_string_lossy();
                pb.set_message(format!("Transcribing {}", file_name));

                match engine.transcribe_file(&audio_path.to_string_lossy(), config.language.as_deref()) {
                    Ok(result) => {
                        let merged_segments = segment_analyzer.merge_segments(&result.segments);
                        let metrics = metrics_calc.calculate(&merged_segments);

                        let full_raw_text = merged_segments
                            .iter()
                            .map(|s| s.text.trim())
                            .collect::<Vec<_>>()
                            .join(" ");

                        let formatted_text = formatter.format_text(&full_raw_text, &config.formatting_style);
                        let report = renderer.render_report(
                            &audio_path.to_string_lossy(),
                            &merged_segments,
                            &metrics,
                            &formatted_text,
                            &config.model_name,
                            &result.backend,
                            &config.formatting_style,
                        );

                        let stem = audio_path.file_stem().unwrap_or_default().to_string_lossy();
                        let out_file = config.output_dir.join(format!("{}_transcription.md", stem));
                        let _ = fs::write(out_file, report);

                        if let Ok(mut dur) = total_audio_duration.lock() {
                            *dur += result.duration_seconds;
                        }

                        completed.fetch_add(1, Ordering::Relaxed);
                    }
                    Err(_) => {
                        failed.fetch_add(1, Ordering::Relaxed);
                    }
                }

                pb.inc(1);
            });
        });

        pb.finish_with_message("Batch transcription complete!");

        let elapsed = start_time.elapsed().as_secs_f64();
        let total_audio = *total_audio_duration.lock().unwrap();
        let throughput = if elapsed > 0.0 { total_audio / elapsed } else { 0.0 };

        let summary = BatchSummary {
            total_files,
            completed_files: completed.load(Ordering::Relaxed),
            failed_files: failed.load(Ordering::Relaxed),
            total_audio_seconds: total_audio,
            elapsed_seconds: elapsed,
            throughput_x_realtime: throughput,
        };

        self.bus.publish(
            &Event::new(EventType::BatchCompleted, Some("BatchProcessor"))
                .with_data("completed", &summary.completed_files.to_string())
                .with_data("failed", &summary.failed_files.to_string()),
        );

        Ok(summary)
    }
}

fn num_cpus() -> usize {
    std::thread::available_parallelism()
        .map(|n| n.get())
        .unwrap_or(4)
}
