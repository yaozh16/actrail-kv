//! 验证旧数据混读、压缩期间的快照、崩溃恢复与校验和错误。
use std::{fs, num::NonZeroU64, path::Path, time::Duration};

use actrail_kv_artifacts::CapturedRequest;
use actrail_kv_storage::{
    open_store, CaptureFilter, StorageBackendKind, StorageConfig, StoreAccess,
};
use futures_util::TryStreamExt;
use rusqlite::Connection;
use serde_json::json;

fn settings(dir: &Path, backend: StorageBackendKind) -> StorageConfig {
    let mut config = StorageConfig {
        backend,
        ..Default::default()
    };
    config.retention.as_mut().unwrap().max_age_seconds = 0;
    config.backends.sqlite.as_mut().unwrap().path = dir.join("captures.sqlite");
    config.backends.ndjson.as_mut().unwrap().directory = dir.into();
    config
}

fn record(i: usize) -> CapturedRequest {
    serde_json::from_value(json!({
        "captured_at": format!("2099-01-01T00:00:{i:02}Z"),
        "comparison": {"endpoint_key": "demo"},
        "session_key": "demo",
        "payload": {
            "messages": [
                {"role": "system", "content": format!("turn {i}\n{}", "重复 指令 ".repeat(512))},
                {"role": "user", "content": if i.is_multiple_of(2) { "历史 A" } else { "历史 B" }}
            ],
            "tools": if i.is_multiple_of(2) { ["a", "b"] } else { ["b", "a"] },
            "_actrail_response_usage": {"prompt_tokens": i + 100, "cached_tokens": i}
        }
    }))
    .unwrap()
}

fn corrupt(mut bytes: Vec<u8>) -> Vec<u8> {
    *bytes.last_mut().unwrap() ^= 1;
    bytes
}

#[tokio::test]
async fn sqlite_mixes_old_text_and_blob_and_rejects_bad_checksum() {
    let dir = tempfile::tempdir().unwrap();
    let config = settings(dir.path(), StorageBackendKind::Sqlite);
    let writer = open_store(config, StoreAccess::ReadWrite).await.unwrap();
    let db = Connection::open(dir.path().join("captures.sqlite")).unwrap();
    let original = serde_json::to_string(&record(0)).unwrap();
    db.execute(
        "INSERT INTO captures(session_key,captured_at,record) VALUES('demo',?1,?2)",
        rusqlite::params![record(0).captured_at, original],
    )
    .unwrap();
    writer.append(record(1)).await.unwrap();
    let bytes: Vec<u8> = db
        .query_row("SELECT record FROM captures WHERE id=2", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert!(bytes.len() < original.len());
    let legacy: String = db
        .query_row("SELECT record FROM captures WHERE id=1", [], |row| {
            row.get(0)
        })
        .unwrap();
    assert_eq!(legacy, original);
    let scan = writer.scan(CaptureFilter::default()).await.unwrap();
    assert_eq!(
        scan.try_collect::<Vec<_>>().await.unwrap(),
        [record(0), record(1)]
    );
    db.execute("UPDATE captures SET record=?1 WHERE id=2", [corrupt(bytes)])
        .unwrap();
    let scan = writer.scan(CaptureFilter::default()).await.unwrap();
    assert!(scan.try_collect::<Vec<_>>().await.is_err());
}

async fn wait_for_archive(source: &Path) {
    tokio::time::timeout(Duration::from_secs(8), async {
        while source.exists() {
            tokio::time::sleep(Duration::from_millis(10)).await;
        }
    })
    .await
    .expect("segment was not compressed");
    assert!(source.with_extension("ndjson.zst").is_file());
}

#[tokio::test]
async fn snapshot_follows_replaced_segment_and_keeps_original_boundary() {
    let dir = tempfile::tempdir().unwrap();
    let mut config = settings(dir.path(), StorageBackendKind::Ndjson);
    let size = serde_json::to_vec(&record(0)).unwrap().len() as u64 + 1;
    config.backends.ndjson.as_mut().unwrap().max_segment_bytes =
        NonZeroU64::new(4 * size + 64).unwrap();
    let writer = open_store(config.clone(), StoreAccess::ReadWrite)
        .await
        .unwrap();
    for i in 0..5 {
        writer.append(record(i)).await.unwrap();
    }
    let source = fs::read_dir(dir.path())
        .unwrap()
        .map(|e| e.unwrap().path())
        .find(|p| p.to_string_lossy().contains("_1_") && p.extension().unwrap() == "ndjson")
        .unwrap();
    // 扫描队列只能缓存两行，读者在首片阻塞。下一片在打开后追加并轮转。
    let snapshot = writer.scan(CaptureFilter::default()).await.unwrap();
    for i in 5..9 {
        writer.append(record(i)).await.unwrap();
    }
    wait_for_archive(&source).await;
    assert_eq!(
        snapshot.try_collect::<Vec<_>>().await.unwrap(),
        (0..5).map(record).collect::<Vec<_>>()
    );
    let live = writer.scan(CaptureFilter::default()).await.unwrap();
    assert_eq!(
        live.try_collect::<Vec<_>>().await.unwrap(),
        (0..9).map(record).collect::<Vec<_>>()
    );

    // 实际压缩字节计量允许在两个原始行的额度下保留这九条记录。
    drop(writer);
    config.retention.as_mut().unwrap().max_size_bytes = NonZeroU64::new(2 * size).unwrap();
    let reopened = open_store(config, StoreAccess::ReadWrite).await.unwrap();
    let scan = reopened.scan(CaptureFilter::default()).await.unwrap();
    assert_eq!(
        scan.try_collect::<Vec<_>>().await.unwrap(),
        (0..9).map(record).collect::<Vec<_>>()
    );
}

#[tokio::test]
async fn historical_archive_recovers_interrupted_publish_and_reports_damage() {
    let dir = tempfile::tempdir().unwrap();
    let config = settings(dir.path(), StorageBackendKind::Ndjson);
    let source = dir.path().join("capture_0_3600_0_abcdefghijkl.ndjson");
    let mut request = record(0);
    request.captured_at = "1970-01-01T00:01:00Z".into();
    let original = format!("{}\n", serde_json::to_string(&request).unwrap());
    fs::write(&source, format!("{original}partial")).unwrap();
    let writer = open_store(config.clone(), StoreAccess::ReadWrite)
        .await
        .unwrap();
    wait_for_archive(&source).await;
    drop(writer);
    let archive = source.with_extension("ndjson.zst");
    let interrupted = dir.path().join(".actrail-zstd-123456abcdef");
    fs::write(&interrupted, b"partial").unwrap();
    fs::write(&source, original).unwrap();
    for access in [StoreAccess::ReadOnly, StoreAccess::ReadWrite] {
        let store = open_store(config.clone(), access).await.unwrap();
        let scan = store.scan(CaptureFilter::default()).await.unwrap();
        assert_eq!(
            scan.try_collect::<Vec<_>>().await.unwrap(),
            [request.clone()]
        );
    }
    assert!(!source.exists() && !interrupted.exists());
    // 发布后若旧路径被其他程序写入，恢复过程必须保留两份文件。
    fs::write(&source, b"conflicting record\n").unwrap();
    assert!(open_store(config.clone(), StoreAccess::ReadWrite)
        .await
        .is_err());
    assert!(source.exists() && archive.exists());
    fs::remove_file(source).unwrap();
    fs::write(&archive, corrupt(fs::read(&archive).unwrap())).unwrap();
    let store = open_store(config, StoreAccess::ReadOnly).await.unwrap();
    let scan = store.scan(CaptureFilter::default()).await.unwrap();
    assert!(scan.try_collect::<Vec<_>>().await.is_err());
}
