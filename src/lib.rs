pub mod audio;
pub mod batch;
pub mod bus;
pub mod cli;
pub mod config;
pub mod engine;
pub mod format;
pub mod metrics;
pub mod renderer;
pub mod runner;
pub mod segment_analyzer;
pub mod subtitles;

pub fn version() -> &'static str {
    "4.2.0"
}
