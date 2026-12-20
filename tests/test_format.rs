use insightron::format::TextFormatter;

#[test]
fn test_punctuation_cleaning() {
    let formatter = TextFormatter::new();
    let dirty = "Hello , world ! This is a test .";
    let cleaned = formatter.clean_punctuation(dirty);
    assert_eq!(cleaned, "Hello, world! This is a test.");
}

#[test]
fn test_filler_removal() {
    let formatter = TextFormatter::new();
    let text_with_fillers = "Um so we ah went to the store and er bought bread uh yesterday.";
    let cleaned = formatter.remove_fillers(text_with_fillers);
    assert_eq!(cleaned, "so we went to the store and bought bread yesterday.");
}

#[test]
fn test_safe_latex_replacement() {
    let formatter = TextFormatter::new();
    let spoken_math = "The value of alpha and beta is plus or minus five squared.";
    let converted = formatter.apply_safe_latex(spoken_math);
    assert_eq!(converted, r"The value of $\alpha$ and $\beta$ is $\pm$ five $^2$.");
}

#[test]
fn test_bullets_profile() {
    let formatter = TextFormatter::new();
    let speech = "First sentence. Second sentence. Third sentence. Fourth sentence.";
    let formatted = formatter.format_text(speech, "bullets");
    assert!(formatted.starts_with("- First sentence. Second sentence."));
    assert!(formatted.contains("- Third sentence. Fourth sentence."));
}

#[test]
fn test_meeting_notes_profile() {
    let formatter = TextFormatter::new();
    let raw = "Um we need to finish the sprint backlog. Uh we also have action items.";
    let notes = formatter.format_text(raw, "meeting_notes");
    assert!(notes.starts_with("### Meeting Highlights"));
    // Fillers removed
    assert!(!notes.contains("Um"));
    assert!(!notes.contains("Uh"));
    assert!(notes.contains("- we need to finish the sprint backlog."));
}
