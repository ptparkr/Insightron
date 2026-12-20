use insightron::engine::Segment;
use insightron::segment_analyzer::SegmentAnalyzer;

#[test]
fn test_merge_segments_continuous_speech() {
    let analyzer = SegmentAnalyzer::new(1.0);
    let segments = vec![
        Segment::new(0, 0.0, 1.5, "This is part one"),
        Segment::new(1, 1.8, 3.0, "and this continues the thought."),
    ];

    let merged = analyzer.merge_segments(&segments);
    assert_eq!(merged.len(), 1);
    assert_eq!(merged[0].start, 0.0);
    assert_eq!(merged[0].end, 3.0);
    assert_eq!(merged[0].text, "This is part one and this continues the thought.");
}

#[test]
fn test_preserve_sentence_boundary() {
    let analyzer = SegmentAnalyzer::new(1.0);
    let segments = vec![
        Segment::new(0, 0.0, 1.5, "This is a full sentence."),
        Segment::new(1, 1.8, 3.0, "This is another sentence."),
    ];

    let merged = analyzer.merge_segments(&segments);
    // Should NOT merge across sentence end '.'
    assert_eq!(merged.len(), 2);
}

#[test]
fn test_separate_different_speakers() {
    let analyzer = SegmentAnalyzer::new(1.0);
    let segments = vec![
        Segment::new(0, 0.0, 1.5, "Hello there").with_speaker("Speaker A"),
        Segment::new(1, 1.8, 3.0, "General Kenobi").with_speaker("Speaker B"),
    ];

    let merged = analyzer.merge_segments(&segments);
    assert_eq!(merged.len(), 2);
}
