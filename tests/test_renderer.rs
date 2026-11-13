use insightron::engine::Segment;
use insightron::metrics::MetricsCalculator;
use insightron::renderer::MarkdownRenderer;

#[test]
fn test_render_report_structure() {
    let renderer = MarkdownRenderer;
    let segments = vec![
        Segment::new(0, 0.0, 3.0, "Hello and welcome to the show.").with_speaker("Host"),
    ];

    let metrics_calc = MetricsCalculator::default();
    let metrics = metrics_calc.calculate(&segments);

    let report = renderer.render_report(
        "sample.mp3",
        &segments,
        &metrics,
        "Hello and welcome to the show.",
        "medium",
        "Rust Native Engine",
        "paragraphs",
    );

    assert!(report.contains("# 🎤 Insightron Transcription Report"));
    assert!(report.contains("**Source File:** `sample.mp3`"));
    assert!(report.contains("## 📊 Quality & Performance Dashboard"));
    assert!(report.contains("## 📝 Transcript"));
    assert!(report.contains("## ⏱️ Timestamped Segments"));
    assert!(report.contains("## ⚙️ Raw Metadata"));
}
