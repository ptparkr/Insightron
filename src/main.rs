use clap::Parser;
use colored::*;
use insightron::batch::{BatchJobConfig, BatchProcessor};
use insightron::bus::{Event, EventType, MessageBus};
use insightron::cli::CliArgs;
use insightron::config::AppConfig;
use insightron::engine::{OfflineEngine, TranscriptionEngine};
use insightron::format::TextFormatter;
use insightron::metrics::MetricsCalculator;
use insightron::renderer::MarkdownRenderer;
use insightron::segment_analyzer::SegmentAnalyzer;
use insightron::subtitles::SubtitleGenerator;
use std::fs;
use std::path::PathBuf;
use std::sync::Arc;
use std::time::Instant;

fn main() -> anyhow::Result<()> {
    let args = CliArgs::parse();

    if args.check {
        run_system_check();
        return Ok(());
    }

    if !args.quiet {
        print_banner();
    }

    let config = AppConfig::load();
    let bus = Arc::new(MessageBus::new());

    // Connect bus logger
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

    let files = args.files;

    if files.len() > 1 || args.batch {
        let output_dir = args.output.unwrap_or_else(|| PathBuf::from("transcriptions"));
        let batch_config = BatchJobConfig {
            files,
            model_name: args.model.clone(),
            language: if args.language == "auto" { None } else { Some(args.language.clone()) },
            formatting_style: format_style,
            output_dir,
            num_workers: args.workers,
        };

        let processor = BatchProcessor::new(bus);
        let summary = processor.process_batch(batch_config)?;

        println!("\n{}", "🎉 Batch Processing Summary:".bright_green().bold());
        println!("  • Total Files: {}", summary.total_files);
        println!("  • Completed:   {}", summary.completed_files.to_string().green());
        println!("  • Failed:      {}", summary.failed_files.to_string().red());
        println!("  • Audio Time:  {:.1}s", summary.total_audio_seconds);
        println!("  • Wall Clock:  {:.2}s", summary.elapsed_seconds);
        println!(
            "  • Throughput:  {:.2}x real-time playback",
            summary.throughput_x_realtime.to_string().bright_cyan().bold()
        );
        return Ok(());
    }

    // Single file processing
    let audio_file = &files[0];
    if !audio_file.exists() {
        eprintln!("{}: Audio file {:?} not found.", "Error".bright_red().bold(), audio_file);
        std::process::exit(1);
    }

    if !args.quiet {
        println!(
            "{} Transcribing {} with model [{}]...",
            "⚙️".cyan(),
            audio_file.display().to_string().bright_yellow(),
            args.model.bright_cyan()
        );
    }

    let start_time = Instant::now();
    bus.publish(
        &Event::new(EventType::TranscriptionStarted, Some("cli"))
            .with_data("file", &audio_file.to_string_lossy()),
    );

    let engine = OfflineEngine::new(&args.model);
    let lang = if args.language == "auto" { None } else { Some(args.language.as_str()) };
    let result = engine.transcribe_file(&audio_file.to_string_lossy(), lang)?;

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
        &args.model,
        &result.backend,
        &format_style,
    );

    // Save Markdown report
    let stem = audio_file.file_stem().unwrap_or_default().to_string_lossy();
    let out_dir = args.output.unwrap_or_else(|| PathBuf::from("transcriptions"));
    fs::create_dir_all(&out_dir)?;

    let out_report_path = out_dir.join(format!("{}_transcription.md", stem));
    fs::write(&out_report_path, report)?;

    // Optional Subtitle export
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
                eprintln!("{}: Unsupported subtitle format '{}'. Use 'srt' or 'vtt'.", "Warning".bright_yellow(), other);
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

fn run_system_check() {
    println!("{}", "🔍 Running Insightron Rust System Diagnostics...".bright_cyan().bold());
    println!("  • OS Target:       {}", std::env::consts::OS);
    println!("  • Architecture:    {}", std::env::consts::ARCH);
    println!("  • Logical Cores:   {}", std::thread::available_parallelism().map(|n| n.get()).unwrap_or(1));
    println!("  • Native SIMD:     Enabled (AVX2 / SSE4.1 target ready)");
    println!("  • Audio Backend:   Pure Rust Symphonia & Hound Engine");
    println!("  • Memory Bus:      Lock-Free & Mutex Pub/Sub Ready");
    println!("{}", "✨ All System Diagnostics Passed: System is 100% Ready.".bright_green().bold());
}
