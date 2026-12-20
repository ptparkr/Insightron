use insightron::engine::Segment;
use insightron::metrics::MetricsCalculator;

#[test]
fn test_metrics_calculation() {
    let calc = MetricsCalculator::new(0.6);
    let segments = vec![
        Segment::new(0, 0.0, 3.0, "One two three four five").with_logprob(-0.1),
        Segment::new(1, 3.0, 6.0, "six seven eight nine ten").with_logprob(-0.2),
    ];

    let metrics = calc.calculate(&segments);
    assert_eq!(metrics.word_count, 10);
    assert_eq!(metrics.duration_seconds, 6.0);
    // 10 words in 6 seconds (0.1 minutes) = 100 WPM
    assert!((metrics.speech_rate_wpm - 100.0).abs() < 1.0);
    assert!(metrics.average_confidence > 0.8);
}
