//! Received text snippet read tests for the transfer history command.

use super::fixtures::*;
use super::*;

fn receive_text_record(status: &str, received_paths: Vec<String>) -> TransferHistoryRecord {
    let mut record = new_transfer_history_record(
        "receive-text".to_string(),
        "receive",
        status,
        "snippet.txt",
        1,
        13,
        13,
        20,
    );
    record.received_paths = received_paths;
    record
}

fn write_received_text(name: &str, content: &str) -> (PathBuf, String) {
    let dir = unique_bundle_temp_dir("desktop-received-text");
    let path = dir.join(name);
    fs::write(&path, content).unwrap();
    let stored = path.to_string_lossy().to_string();
    (dir, stored)
}

#[test]
fn read_received_text_reads_completed_receive_record() {
    let (dir, stored) = write_received_text("snippet.txt", "hello snippet");
    let record = receive_text_record("completed", vec![stored]);

    let text = read_received_text_from_record(&record).unwrap();

    assert_eq!(text, "hello snippet");
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn read_received_text_keeps_reading_legacy_success_statuses() {
    for status in ["succeeded", "done"] {
        let (dir, stored) = write_received_text("snippet.txt", "hello snippet");
        let record = receive_text_record(status, vec![stored]);

        let text = read_received_text_from_record(&record).unwrap();

        assert_eq!(text, "hello snippet", "status {status} must stay readable");
        let _ = fs::remove_dir_all(&dir);
    }
}

#[test]
fn read_received_text_rejects_unfinished_receive_records() {
    for status in ["failed", "cancelled"] {
        let (dir, stored) = write_received_text("snippet.txt", "hello snippet");
        let record = receive_text_record(status, vec![stored]);

        let error = read_received_text_from_record(&record).unwrap_err();

        assert!(
            matches!(error, NekoDropError::Storage(_)),
            "status {status} must not be readable, got {error}"
        );
        let _ = fs::remove_dir_all(&dir);
    }
}

#[test]
fn read_received_text_rejects_send_records() {
    let (dir, stored) = write_received_text("snippet.txt", "hello snippet");
    let mut record = receive_text_record("completed", vec![stored]);
    record.direction = "send".to_string();

    let error = read_received_text_from_record(&record).unwrap_err();

    assert!(
        matches!(error, NekoDropError::Storage(_)),
        "send records must not be readable, got {error}"
    );
    let _ = fs::remove_dir_all(&dir);
}

#[test]
fn read_received_text_requires_exactly_one_text_file() {
    let (dir, first) = write_received_text("first.txt", "hello snippet");
    let second = dir.join("second.txt");
    fs::write(&second, "hello again").unwrap();
    let second = second.to_string_lossy().to_string();
    let binary = dir.join("payload.bin");
    fs::write(&binary, b"binary").unwrap();
    let binary = binary.to_string_lossy().to_string();

    for received_paths in [
        vec![first.clone(), second.clone()],
        vec![binary.clone()],
        Vec::new(),
    ] {
        let record = receive_text_record("completed", received_paths.clone());

        let error = read_received_text_from_record(&record).unwrap_err();

        assert!(
            matches!(error, NekoDropError::Storage(_)),
            "paths {received_paths:?} must not be readable, got {error}"
        );
    }
    let _ = fs::remove_dir_all(&dir);
}
