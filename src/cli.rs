use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug)]
#[command(
    name = "insightron",
    author = "Insightron Team",
    version = "4.2.0",
    about = "High-Performance AI Audio Transcription Suite built in Rust",
    long_about = "Insightron transforms spoken audio into beautifully structured, actionable insights with lightning-fast local AI."
)]
pub struct CliArgs {
    /// Audio files to transcribe
    #[arg(required_unless_present = "check")]
    pub files: Vec<PathBuf>,

    /// Whisper model size
    #[arg(short, long, default_value = "medium")]
    pub model: String,

    /// Text formatting profile (auto, paragraphs, minimal, bullets, thinking_session, meeting_notes, study_notes)
    #[arg(short, long, default_value = "auto")]
    pub format: String,

    /// Language code (e.g. en, es, fr, de) or 'auto'
    #[arg(short, long, default_value = "auto")]
    pub language: String,

    /// Custom output directory or file path
    #[arg(short, long)]
    pub output: Option<PathBuf>,

    /// Run in parallel batch processing mode
    #[arg(short, long)]
    pub batch: bool,

    /// Number of parallel worker threads
    #[arg(short, long, default_value = "0")]
    pub workers: usize,

    /// Export subtitles (srt or vtt) alongside transcript
    #[arg(long)]
    pub subtitles: Option<String>,

    /// Run hardware diagnostics and environment health check
    #[arg(long)]
    pub check: bool,

    /// Enable verbose progress output
    #[arg(short, long)]
    pub verbose: bool,

    /// Suppress all non-error output
    #[arg(short, long)]
    pub quiet: bool,
}
