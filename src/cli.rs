use clap::Parser;
use std::path::PathBuf;

#[derive(Parser, Debug, Clone)]
#[command(
    name = "insightron",
    author = "Insightron Team",
    version = "4.2.0",
    about = "High-Performance AI Audio Transcription Suite built in Rust",
    long_about = "Insightron transforms spoken audio into beautifully structured, actionable insights with fast local AI."
)]
pub struct CliArgs {
    /// Audio files to transcribe
    #[arg(required_unless_present_any = ["check", "download_only"])]
    pub files: Vec<PathBuf>,

    /// Whisper model size or local path (e.g. tiny, base, small, medium, large-v3, distil-large-v2)
    #[arg(short, long)]
    pub model: Option<String>,

    /// Text formatting profile (auto, paragraphs, minimal, bullets, thinking_session, meeting_notes, study_notes)
    #[arg(short, long, default_value = "auto")]
    pub format: String,

    /// Language code (e.g. en, es, fr, de) or 'auto'
    #[arg(short, long, default_value = "auto")]
    pub language: String,

    /// Inference device (auto, cuda, cpu)
    #[arg(short, long)]
    pub device: Option<String>,

    /// Quantization compute type (auto, float16, int8_float16, int8, float32)
    #[arg(long)]
    pub compute_type: Option<String>,

    /// Beam search size override
    #[arg(long)]
    pub beam_size: Option<usize>,

    /// Custom output directory
    #[arg(short, long)]
    pub output: Option<PathBuf>,

    /// Run in batch processing mode
    #[arg(short, long)]
    pub batch: bool,

    /// Number of parallel worker threads (for offline/CPU post-processing)
    #[arg(short, long, default_value = "0")]
    pub workers: usize,

    /// Export subtitles (srt or vtt) alongside transcript
    #[arg(long)]
    pub subtitles: Option<String>,

    /// Only use locally cached models; fail fast instead of downloading
    #[arg(long)]
    pub local_only: bool,

    /// Download/verify the selected model in local cache and exit
    #[arg(long)]
    pub download_only: bool,

    /// Use built-in offline mock engine (for testing/demos without a model)
    #[arg(long)]
    pub offline: bool,

    /// Explicit Python executable path with faster-whisper installed
    #[arg(long)]
    pub python: Option<PathBuf>,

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
