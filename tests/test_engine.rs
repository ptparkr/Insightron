use insightron::engine::{
    check_hf_model_cache_in, resolve_hf_repo_id, OfflineEngine, TranscriptionEngine,
    ModelCacheStatus,
};
use std::fs;
use tempfile::tempdir;

#[test]
fn test_resolve_hf_repo_id() {
    assert_eq!(resolve_hf_repo_id("medium"), "Systran/faster-whisper-medium");
    assert_eq!(resolve_hf_repo_id("tiny"), "Systran/faster-whisper-tiny");
    assert_eq!(
        resolve_hf_repo_id("openai/whisper-small"),
        "Systran/faster-whisper-small"
    );
    assert_eq!(
        resolve_hf_repo_id("distil-large-v3"),
        "Systran/faster-distil-whisper-large-v3"
    );
    assert_eq!(
        resolve_hf_repo_id("large-v3-turbo"),
        "mobiuslabsgmbh/faster-whisper-large-v3-turbo"
    );
}

#[test]
fn test_cache_status_missing_incomplete_and_ready() {
    let tmp = tempdir().unwrap();

    // Missing
    match check_hf_model_cache_in(tmp.path(), "medium") {
        ModelCacheStatus::Missing { repo_id } => {
            assert_eq!(repo_id, "Systran/faster-whisper-medium");
        }
        other => panic!("Expected Missing, got {:?}", other),
    }

    // Incomplete download blobs
    let blobs = tmp
        .path()
        .join("models--Systran--faster-whisper-medium")
        .join("blobs");
    fs::create_dir_all(&blobs).unwrap();
    fs::write(blobs.join("abc123.incomplete"), vec![0u8; 1024]).unwrap();

    match check_hf_model_cache_in(tmp.path(), "medium") {
        ModelCacheStatus::Incomplete {
            incomplete_files,
            incomplete_bytes,
            ..
        } => {
            assert_eq!(incomplete_files, 1);
            assert_eq!(incomplete_bytes, 1024);
        }
        other => panic!("Expected Incomplete, got {:?}", other),
    }

    // Complete snapshot with non-empty model.bin
    let snap = tmp
        .path()
        .join("models--Systran--faster-whisper-medium")
        .join("snapshots")
        .join("deadbeef");
    fs::create_dir_all(&snap).unwrap();
    fs::write(snap.join("model.bin"), vec![1u8; 2048]).unwrap();

    match check_hf_model_cache_in(tmp.path(), "medium") {
        ModelCacheStatus::Ready { size_bytes, .. } => {
            assert_eq!(size_bytes, 2048);
        }
        other => panic!("Expected Ready, got {:?}", other),
    }
}

#[test]
fn test_offline_engine_is_honestly_labeled() {
    let engine = OfflineEngine::new("tiny");
    let res = engine.transcribe_file("dummy.wav", Some("en")).unwrap();
    assert_eq!(res.language, "en");
    assert_eq!(res.segments.len(), 3);
    assert!(res.backend.to_lowercase().contains("mock"));
}
