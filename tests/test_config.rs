use insightron::config::AppConfig;

#[test]
fn test_default_config() {
    let cfg = AppConfig::default();
    assert_eq!(cfg.model.name, "medium");
    assert_eq!(cfg.model.compute_type, "int8");
    assert_eq!(cfg.post_processing.formatting_profile, "thinking_session");
    assert_eq!(cfg.audio_preprocess.loudness.target_lufs, -23.0);
    assert_eq!(cfg.runtime.worker_count, 1);
}

#[test]
fn test_load_toml_string() {
    let toml_data = r#"
        [model]
        name = "large-v3"
        compute_type = "float16"
        quality_mode = "deep"

        [audio_preprocess.loudness]
        enabled = false
        target_lufs = -18.0

        [post_processing]
        formatting_profile = "meeting_notes"
    "#;

    let cfg: AppConfig = toml::from_str(toml_data).expect("Failed to parse TOML");
    assert_eq!(cfg.model.name, "large-v3");
    assert_eq!(cfg.model.compute_type, "float16");
    assert_eq!(cfg.model.quality_mode, "deep");
    assert!(!cfg.audio_preprocess.loudness.enabled);
    assert_eq!(cfg.audio_preprocess.loudness.target_lufs, -18.0);
    assert_eq!(cfg.post_processing.formatting_profile, "meeting_notes");
}
