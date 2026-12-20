use insightron::engine::Segment;
use insightron::subtitles::SubtitleGenerator;

#[test]
fn test_srt_time_formatting() {
    assert_eq!(SubtitleGenerator::format_srt_time(0.0), "00:00:00,000");
    assert_eq!(SubtitleGenerator::format_srt_time(65.432), "00:01:05,432");
    assert_eq!(SubtitleGenerator::format_srt_time(3661.123), "01:01:01,123");
}

#[test]
fn test_vtt_time_formatting() {
    assert_eq!(SubtitleGenerator::format_vtt_time(0.0), "00:00:00.000");
    assert_eq!(SubtitleGenerator::format_vtt_time(65.432), "00:01:05.432");
}

#[test]
fn test_srt_generation() {
    let segments = vec![
        Segment::new(0, 0.0, 2.5, "First subtitle line"),
        Segment::new(1, 2.8, 5.0, "Second subtitle line"),
    ];

    let srt = SubtitleGenerator::to_srt(&segments);
    assert!(srt.contains("1\n00:00:00,000 --> 00:00:02,500\nFirst subtitle line"));
    assert!(srt.contains("2\n00:00:02,800 --> 00:00:05,000\nSecond subtitle line"));
}
