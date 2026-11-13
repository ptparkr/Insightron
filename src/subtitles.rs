use crate::engine::Segment;

pub struct SubtitleGenerator;

impl SubtitleGenerator {
    /// Formats seconds into SRT timestamp format: HH:MM:SS,mmm
    pub fn format_srt_time(seconds: f64) -> String {
        let total_millis = (seconds * 1000.0).round() as u64;
        let millis = total_millis % 1000;
        let total_seconds = total_millis / 1000;
        let s = total_seconds % 60;
        let total_minutes = total_seconds / 60;
        let m = total_minutes % 60;
        let h = total_minutes / 60;

        format!("{:02}:{:02}:{:02},{:03}", h, m, s, millis)
    }

    /// Formats seconds into WebVTT timestamp format: HH:MM:SS.mmm
    pub fn format_vtt_time(seconds: f64) -> String {
        let total_millis = (seconds * 1000.0).round() as u64;
        let millis = total_millis % 1000;
        let total_seconds = total_millis / 1000;
        let s = total_seconds % 60;
        let total_minutes = total_seconds / 60;
        let m = total_minutes % 60;
        let h = total_minutes / 60;

        format!("{:02}:{:02}:{:02}.{:03}", h, m, s, millis)
    }

    /// Generates standard SRT subtitle text.
    pub fn to_srt(segments: &[Segment]) -> String {
        let mut out = String::new();
        for (i, seg) in segments.iter().enumerate() {
            let start = Self::format_srt_time(seg.start);
            let end = Self::format_srt_time(seg.end);
            out.push_str(&format!("{}\n{} --> {}\n{}\n\n", i + 1, start, end, seg.text.trim()));
        }
        out
    }

    /// Generates standard WebVTT subtitle text.
    pub fn to_vtt(segments: &[Segment]) -> String {
        let mut out = String::from("WEBVTT\n\n");
        for (i, seg) in segments.iter().enumerate() {
            let start = Self::format_vtt_time(seg.start);
            let end = Self::format_vtt_time(seg.end);
            out.push_str(&format!("{}: {} --> {}\n{}\n\n", i + 1, start, end, seg.text.trim()));
        }
        out
    }
}
