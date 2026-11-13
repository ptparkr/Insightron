use insightron::audio::{AudioBuffer, AudioPreprocessor};
use tempfile::NamedTempFile;

#[test]
fn test_audio_buffer_duration() {
    let samples = vec![0.0f32; 32000];
    let buffer = AudioBuffer::new(samples, 16000, 1);
    assert_eq!(buffer.duration_seconds(), 2.0);
}

#[test]
fn test_to_mono() {
    // 2 stereo frames: [left1, right1, left2, right2]
    let stereo = vec![1.0f32, 0.5f32, -0.4f32, 0.2f32];
    let buffer = AudioBuffer::new(stereo, 16000, 2);
    let mono = AudioPreprocessor::to_mono(&buffer);
    assert_eq!(mono.channels, 1);
    assert_eq!(mono.samples.len(), 2);
    assert!((mono.samples[0] - 0.75).abs() < 1e-5);
    assert!((mono.samples[1] - (-0.1)).abs() < 1e-5);
}

#[test]
fn test_peak_normalize() {
    let mut buffer = AudioBuffer::new(vec![0.2, -0.5, 0.1], 16000, 1);
    AudioPreprocessor::peak_normalize(&mut buffer, 1.0);
    // Highest magnitude was 0.5, scaled to 1.0
    assert!((buffer.samples[1] - (-1.0)).abs() < 1e-5);
}

#[test]
fn test_trim_silence() {
    let buffer = AudioBuffer::new(vec![0.01, 0.02, 0.5, 0.8, 0.02, 0.01], 16000, 1);
    let trimmed = AudioPreprocessor::trim_silence(&buffer, 0.1);
    assert_eq!(trimmed.samples, vec![0.5, 0.8]);
}

#[test]
fn test_wav_save_and_load() {
    let temp = NamedTempFile::new().unwrap();
    let original = AudioBuffer::new(vec![0.1, -0.2, 0.3, -0.4], 16000, 1);
    AudioPreprocessor::save_wav(&original, temp.path()).unwrap();

    let loaded = AudioPreprocessor::load_wav(temp.path()).unwrap();
    assert_eq!(loaded.sample_rate, 16000);
    assert_eq!(loaded.channels, 1);
    assert_eq!(loaded.samples.len(), original.samples.len());
}
