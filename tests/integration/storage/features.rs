//! Exercise real storage behavior and disabled-backend errors for each feature set.
use actrail_kv_artifacts::{CapturedRequest, ComparisonMetadata};
use actrail_kv_storage::{
    open_legacy_ndjson, open_store, CaptureFilter, StorageBackendKind, StorageConfig, StorageError,
    StoreAccess,
};
use futures_util::TryStreamExt;

#[tokio::test]
async fn compiled_backends_round_trip_and_disabled_backends_fail() {
    for (backend, enabled, name) in [
        (
            StorageBackendKind::Ndjson,
            cfg!(feature = "ndjson"),
            "ndjson",
        ),
        (
            StorageBackendKind::Sqlite,
            cfg!(feature = "sqlite"),
            "sqlite",
        ),
    ] {
        let directory = tempfile::tempdir().unwrap();
        let config = StorageConfig {
            backend,
            ..Default::default()
        }
        .resolve(directory.path())
        .unwrap();
        let result = open_store(config, StoreAccess::ReadWrite).await;
        if !enabled {
            let Err(StorageError::InvalidConfig(message)) = result else {
                panic!("disabled {name} backend did not return its feature error")
            };
            assert!(
                message.contains("not compiled") && message.contains(name),
                "{message}"
            );
            continue;
        }
        let store = result.unwrap();
        let record = CapturedRequest {
            captured_at: time::OffsetDateTime::now_utc()
                .format(&time::format_description::well_known::Rfc3339)
                .unwrap(),
            source: None,
            session_key: Some("feature-test".into()),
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
    }
}

#[tokio::test]
async fn default_store_uses_an_available_backend() {
    let directory = tempfile::tempdir().unwrap();
    let config = StorageConfig::default().resolve(directory.path()).unwrap();
    let result = open_store(config, StoreAccess::ReadWrite).await;
    if cfg!(any(feature = "ndjson", feature = "sqlite")) {
        assert!(result.is_ok());
        if cfg!(feature = "ndjson") {
            assert!(directory.path().join("captures").is_dir());
        } else {
            assert!(directory.path().join("captures.sqlite").is_file());
        }
    } else {
        assert!(matches!(result, Err(StorageError::InvalidConfig(_))));
    }
}

#[tokio::test]
async fn legacy_file_entry_obeys_ndjson_feature() {
    let directory = tempfile::tempdir().unwrap();
    let result = open_legacy_ndjson(directory.path().join("legacy.ndjson")).await;
    assert_eq!(result.is_ok(), cfg!(feature = "ndjson"));
    if !cfg!(feature = "ndjson") {
        assert!(matches!(result, Err(StorageError::InvalidConfig(_))));
    }
}
