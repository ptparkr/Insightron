use crate::batch::{BatchJobConfig, BatchProcessor};
use crate::bus::{Event, EventType, MessageBus};
use crate::cli::CliArgs;
use crate::config::AppConfig;
use crate::engine::{
    check_hf_model_cache, probe_runtime, EngineOptions, FasterWhisperEngine, ModelCacheStatus,
    OfflineEngine, TranscriptionEngine,
};
use crate::format::TextFormatter;
use crate::metrics::MetricsCalculator;
use crate::renderer::MarkdownRenderer;
use crate::segment_analyzer::SegmentAnalyzer;
use crate::subtitles::SubtitleGenerator;
use anyhow::Result;
use colored::*;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

pub fn run_cli(args: CliArgs) -> Result<()> {
    let config = AppConfig::load();

    let model_name = args.model.clone().unwrap_or_else(|| config.model.name.clone());
    let device = args.device.clone().unwrap_or_else(|| config.model.device.clone());
    let compute_type = args
        .compute_type
        .clone()
        .unwrap_or_else(|| "auto".to_string());
    let beam_size = args.beam_size.unwrap_or(config.model.decode.beam_size);

    let engine_options = EngineOptions {
        model_name: model_name.clone(),
        device,
        compute_type,
        beam_size,
        enable_vad: config.model.enable_vad,
        word_timestamps: config.model.decode.word_timestamps,
        local_only: args.local_only,
        python_path: args.python.clone(),
    };

    if args.check {
        run_system_check(&args, &model_name);
        return Ok(());
    }

    if !args.quiet {
        print_banner();
    }

    if args.download_only {
        let cache = check_hf_model_cache(&model_name);
        print_cache_notice(&model_name, &cache);
        let engine = FasterWhisperEngine::new(engine_options)?;
        let backend = engine.ensure_model_ready()?;
        if !args.quiet {
            println!(
                "{} Model '{}' is ready via {}",
                "✅".green(),
                model_name.bright_cyan(),
                backend.bright_green()
            );
        }
        return Ok(());
    }

    let bus = Arc::new(MessageBus::new());

    if args.verbose {
        bus.subscribe_all(|event| {
            println!(
                "{} [{:?}] {}: {:?}",
                "BUS".bright_magenta(),
                event.event_type,
                event.source.as_deref().unwrap_or("core"),
                event.data
            );
        });
    }

    let format_style = if args.format == "auto" {
        config.post_processing.formatting_profile.clone()
    } else {
        args.format.clone()
    };

    let files = args.files.clone();
    let default_out_dir = PathBuf::from(&config.runtime.transcription_folder);

    if files.len() > 1 || args.batch {
        let output_dir = args.output.clone().unwrap_or(default_out_dir);
        if !args.offline && !args.quiet {
            let cache = check_hf_model_cache(&model_name);
            print_cache_notice(&model_name, &cache);
        }
        let batch_config = BatchJobConfig {
            files,
            model_name: model_name.clone(),
            language: if args.language == "auto" {
                None
            } else {
                Some(args.language.clone())
            },
            formatting_style: format_style,
            output_dir,
            num_workers: args.workers,
            engine_options,
            offline: args.offline,
        };

        let processor = BatchProcessor::new(bus);
        let summary = processor.process_batch(batch_config)?;

        if !args.quiet {
            println!("\n{}", "🎉 Batch Processing Summary:".bright_green().bold());
            println!("  • Total Files: {}", summary.total_files);
            println!("  • Completed:   {}", summary.completed_files.to_string().green());
            println!("  • Failed:      {}", summary.failed_files.to_string().red());
            println!("  • Audio Time:  {:.1}s", summary.total_audio_seconds);
            println!("  • Wall Clock:  {:.2}s", summary.elapsed_seconds);
            println!(
                "  • Throughput:  {}x real-time playback",
                format!("{:.2}", summary.throughput_x_realtime).bright_cyan().bold()
            );
        }
        return Ok(());
    }

    // Single file processing
    let audio_file = &files[0];
    if !audio_file.exists() {
        eprintln!(
            "{}: Audio file {:?} not found.",
            "Error".bright_red().bold(),
            audio_file
        );
        std::process::exit(1);
    }

    if !args.offline && !args.quiet {
        let cache = check_hf_model_cache(&model_name);
        print_cache_notice(&model_name, &cache);
    }

    if !args.quiet {
        let mode_label = if args.offline { "offline mock" } else { "faster-whisper" };
        println!(
            "{} Transcribing {} with model [{}] ({})...",
            "⚙️".cyan(),
            audio_file.display().to_string().bright_yellow(),
            model_name.bright_cyan(),
            mode_label
        );
    }

    let start_time = Instant::now();
    bus.publish(
        &Event::new(EventType::TranscriptionStarted, Some("cli"))
            .with_data("file", &audio_file.to_string_lossy()),
    );

    let lang = if args.language == "auto" {
        None
    } else {
        Some(args.language.as_str())
    };

    let result = if args.offline {
        let engine = OfflineEngine::new(&model_name);
        engine.transcribe_file(&audio_file.to_string_lossy(), lang)?
    } else {
        let engine = FasterWhisperEngine::new(engine_options)?;
        engine.transcribe_file(&audio_file.to_string_lossy(), lang)?
    };

    let segment_analyzer = SegmentAnalyzer::default();
    let merged_segments = segment_analyzer.merge_segments(&result.segments);

    let metrics_calc = MetricsCalculator::default();
    let metrics = metrics_calc.calculate(&merged_segments);

    let full_raw_text = merged_segments
        .iter()
        .map(|s| s.text.trim())
        .collect::<Vec<_>>()
        .join(" ");

    let formatter = TextFormatter::new();
    let formatted_text = formatter.format_text(&full_raw_text, &format_style);

    let renderer = MarkdownRenderer;
    let report = renderer.render_report(
        &audio_file.to_string_lossy(),
        &merged_segments,
        &metrics,
        &formatted_text,
        &model_name,
        &result.backend,
        &format_style,
    );

    let stem = audio_file.file_stem().unwrap_or_default().to_string_lossy();
    let out_dir = args.output.clone().unwrap_or(default_out_dir);
    fs::create_dir_all(&out_dir)?;

    let out_report_path = out_dir.join(format!("{}_transcription.md", stem));
    fs::write(&out_report_path, report)?;

    if let Some(sub_type) = args.subtitles.as_deref() {
        match sub_type.to_lowercase().as_str() {
            "srt" => {
                let srt = SubtitleGenerator::to_srt(&merged_segments);
                let sub_path = out_dir.join(format!("{}.srt", stem));
                fs::write(&sub_path, srt)?;
                if !args.quiet {
                    println!("  • Subtitles (SRT): {}", sub_path.display().to_string().green());
                }
            }
            "vtt" => {
                let vtt = SubtitleGenerator::to_vtt(&merged_segments);
                let sub_path = out_dir.join(format!("{}.vtt", stem));
                fs::write(&sub_path, vtt)?;
                if !args.quiet {
                    println!("  • Subtitles (VTT): {}", sub_path.display().to_string().green());
                }
            }
            other => {
                eprintln!(
                    "{}: Unsupported subtitle format '{}'. Use 'srt' or 'vtt'.",
                    "Warning".bright_yellow(),
                    other
                );
            }
        }
    }

    let elapsed = start_time.elapsed().as_secs_f64();
    bus.publish(
        &Event::new(EventType::TranscriptionCompleted, Some("cli"))
            .with_data("elapsed_sec", &elapsed.to_string()),
    );

    if !args.quiet {
        println!("\n{}", "✅ Transcription Successful!".bright_green().bold());
        println!("  • Engine:       {}", result.backend);
        println!("  • Language:     {}", result.language);
        println!("  • Audio Time:   {:.2}s", result.duration_seconds);
        println!("  • Output File:  {}", out_report_path.display().to_string().bright_cyan());
        println!("  • Words:        {}", metrics.word_count);
        println!("  • Speech Rate:  {:.1} WPM", metrics.speech_rate_wpm);
        println!("  • Confidence:   {:.1}%", metrics.average_confidence * 100.0);
        println!("  • Elapsed:      {:.2}s", elapsed);
    }

    Ok(())
}

fn print_banner() {
    println!("{}", "======================================================".bright_blue());
    println!("{}", "  🎤 Insightron v4.2.0 - High-Performance Rust Suite".bright_cyan().bold());
    println!("{}", "======================================================".bright_blue());
}

fn print_cache_notice(model_name: &str, status: &ModelCacheStatus) {
    match status {
        ModelCacheStatus::LocalDir { path } => {
            println!("  • Model cache:  {} (local dir: {})", "READY".green(), path.display());
        }
        ModelCacheStatus::Ready { size_bytes, .. } => {
            let mb = (*size_bytes as f64) / (1024.0 * 1024.0);
            println!("  • Model cache:  {} ('{}', {:.0} MB)", "READY".green(), model_name, mb);
        }
        ModelCacheStatus::Incomplete {
            incomplete_files,
            incomplete_bytes,
            ..
        } => {
            let mb = (*incomplete_bytes as f64) / (1024.0 * 1024.0);
            println!(
                "  • Model cache:  {} ('{}' has {} interrupted download file(s), {:.0} MB partial)",
                "INCOMPLETE".bright_yellow().bold(),
                model_name,
                incomplete_files,
                mb
            );
        }
        ModelCacheStatus::Missing { repo_id } => {
            println!(
                "  • Model cache:  {} ('{}' / {} will be downloaded on first run)",
                "NOT CACHED".yellow(),
                model_name,
                repo_id
            );
        }
    }
}

fn run_system_check(args: &CliArgs, configured_model: &str) {
    println!("{}", "🔍 Running Insightron Rust System Diagnostics...".bright_cyan().bold());
    println!("  • OS / Arch:       {} / {}", std::env::consts::OS, std::env::consts::ARCH);
    println!(
        "  • Logical Cores:   {}",
        std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1)
    );
    println!("  • Configured Model: {}", configured_model.bright_cyan());

    match probe_runtime(args.python.as_deref()) {
        Ok(diag) => {
            println!("  • Python:          {}", diag.python_path);
            println!(
                "  • faster-whisper:  {}",
                diag.faster_whisper_version
                    .as_deref()
                    .map(|v| format!("{} (OK)", v).green().to_string())
                    .unwrap_or_else(|| "NOT INSTALLED".red().to_string())
            );
            println!(
                "  • ctranslate2:     {}",
                diag.ctranslate2_version
                    .as_deref()
                    .map(|v| format!("{} (OK)", v).green().to_string())
                    .unwrap_or_else(|| "NOT INSTALLED".red().to_string())
            );
            if diag.cuda_device_count > 0 {
                let cuda_status = if diag.cublas_available {
                    format!("{} GPU(s), cuBLAS OK ({})", diag.cuda_device_count, diag.cuda_compute_types.join(", "))
                        .green()
                        .to_string()
                } else {
                    format!(
                        "{} GPU(s) detected, but cublas64_12.dll MISSING (CPU fallback). Run: pip install nvidia-cublas-cu12",
                        diag.cuda_device_count
                    )
                    .bright_yellow()
                    .to_string()
                };
                println!("  • CUDA Status:     {}", cuda_status);
            } else {
                println!("  • CUDA Status:     No CUDA GPUs detected (will use CPU int8)");
            }
            println!(
                "  • FFmpeg:          {}",
                diag.ffmpeg_path
                    .as_deref()
                    .map(|p| format!("{} (OK)", p).green().to_string())
                    .unwrap_or_else(|| "NOT FOUND on PATH".yellow().to_string())
            );
        }
        Err(err) => {
            println!("  • Runtime Probe:   {} ({})", "FAILED".red(), err);
        }
    }

    println!("\n{}", "📦 Local Whisper Model Cache (HuggingFace Hub):".bright_cyan().bold());
    for model in ["tiny", "base", "small", "medium", "large-v3"] {
        match check_hf_model_cache(model) {
            ModelCacheStatus::Ready { size_bytes, .. } => {
                let mb = (size_bytes as f64) / (1024.0 * 1024.0);
                println!("  • {:<10} {} ({:.0} MB)", model, "READY".green(), mb);
            }
            ModelCacheStatus::Incomplete {
                incomplete_files,
                incomplete_bytes,
                ..
            } => {
                let mb = (incomplete_bytes as f64) / (1024.0 * 1024.0);
                println!(
                    "  • {:<10} {} ({} partial file(s), {:.0} MB — interrupted download)",
                    model,
                    "INCOMPLETE".bright_yellow().bold(),
                    incomplete_files,
                    mb
                );
            }
            ModelCacheStatus::Missing { .. } => {
                println!("  • {:<10} {}", model, "not cached".dimmed());
            }
            ModelCacheStatus::LocalDir { path } => {
                println!("  • {:<10} {} ({})", model, "LOCAL".green(), path.display());
            }
        }
    }
}
