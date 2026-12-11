//! Verify optional plugin deployment in isolated processes without global env races.
use actrail_kv_artifacts::{CapturedRequest, ComparisonMetadata};
use actrail_kv_storage::{
    open_store, CaptureFilter, StorageBackendKind, StorageConfig, StoreAccess,
};
use futures_util::TryStreamExt;
use std::process::Command;

#[test]
fn ndjson_works_and_sqlite_reports_missing_plugin() {
    let directory = tempfile::tempdir().unwrap();
    let output = Command::new(std::env::current_exe().unwrap())
        .args(["--ignored", "--exact", "optional_plugin_child"])
        .env(
            "ACTRAIL_SQLITE_PLUGIN",
            directory.path().join("missing-plugin.so"),
        )
        .output()
        .unwrap();
    assert!(
        output.status.success(),
        "{}\n{}",
        String::from_utf8_lossy(&output.stdout),
        String::from_utf8_lossy(&output.stderr)
    );
}

// Also run this child under LD_AUDIT with a real plugin path to simulate missing libsqlite3.
#[tokio::test]
#[ignore]
async fn optional_plugin_child() {
    let directory = tempfile::tempdir().unwrap();
    let config = StorageConfig {
        backend: StorageBackendKind::Ndjson,
        ..Default::default()
    }
    .resolve(directory.path())
    .unwrap();
    let store = open_store(config, StoreAccess::ReadWrite).await.unwrap();
    let record = CapturedRequest {
        captured_at: time::OffsetDateTime::now_utc()
            .format(&time::format_description::well_known::Rfc3339)
            .unwrap(),
        source: None,
        session_key: Some("optional-plugin".into()),
        comparison: ComparisonMetadata {
            endpoint_key: "test".into(),
            agent_key: None,
            model_deployment_key: None,
            kv_namespace: None,
        },
        payload: serde_json::json!({"messages": []}),
    };
    store.append(record.clone()).await.unwrap();
    let records: Vec<_> = store
        .scan(CaptureFilter::default())
        .await
        .unwrap()
        .try_collect()
        .await
        .unwrap();
    assert_eq!(records, vec![record]);
    let config = StorageConfig {
        backend: StorageBackendKind::Sqlite,
        ..Default::default()
    }
    .resolve(directory.path())
    .unwrap();
    let error = match open_store(config, StoreAccess::ReadWrite).await {
        Ok(_) => panic!("SQLite unexpectedly opened without its runtime dependency"),
        Err(error) => error,
    };
    assert!(error.to_string().contains("SQLite plugin"), "{error}");
    assert!(error.to_string().contains("ndjson"), "{error}");
}
