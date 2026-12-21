//! 托管 NDJSON 后端隐藏分片轮转、扫描边界和保留期回收。

mod appender;
mod archive;
mod capacity;
mod scan;
mod segments;
use archive::Archiver;
use capacity::Capacity;
use scan::{scan_plain, scan_store};

use std::{
    fs::{self, File, OpenOptions},
    io,
    path::{Path, PathBuf},
    sync::{Arc, Mutex},
};

use actrail_kv_artifacts::CapturedRequest;
use fs2::FileExt;
use futures_util::future::BoxFuture;

use super::StoreAccess;
use crate::{
    filter::capture_time,
    runtime::{scan_blocking, schedule_retention},
    CaptureFilter, CaptureStore, CaptureStream, NdjsonConfig, StorageError,
};

pub use appender::{AppendError, NdjsonAppender};
use segments::{list_segments, repair_tail, Segment, SegmentKey};

/// Initialize this backend before starting its periodic maintenance.
pub(super) async fn open(
    config: NdjsonConfig,
    access: StoreAccess,
) -> Result<Arc<dyn CaptureStore>, StorageError> {
    let retention = config.retention_policy();
    let store =
        Arc::new(tokio::task::spawn_blocking(move || NdjsonStore::open(config, access)).await??);
    if let (StoreAccess::ReadWrite, Some(config)) = (access, retention) {
        schedule_retention(&store, config, NdjsonStore::prune);
    }
    Ok(store)
}

pub(super) async fn open_legacy(path: PathBuf) -> Result<Arc<dyn CaptureStore>, StorageError> {
    let appender = tokio::task::spawn_blocking(move || NdjsonAppender::open(path)).await??;
    Ok(Arc::new(appender))
}

struct Writer {
    compression: tokio::sync::mpsc::Sender<()>,
    _lease: File,
    current: Mutex<Option<Segment>>,
}

struct NdjsonStore {
    config: NdjsonConfig,
    writer: Option<Arc<Writer>>,
}

impl NdjsonStore {
    fn open(config: NdjsonConfig, access: StoreAccess) -> Result<Self, StorageError> {
        let writer = match access {
            StoreAccess::ReadWrite => {
                fs::create_dir_all(&config.directory)?;
                let lease = open_private_file(&config.directory.join(".writer.lock"))?;
                FileExt::try_lock_exclusive(&lease)?;
                open_private_file(&snapshot_lock_path(&config.directory))?;
                Some(Arc::new(Writer {
                    compression: Archiver::start(&config)?,
                    _lease: lease,
                    current: Mutex::new(None),
                }))
            }
            StoreAccess::ReadOnly => {
                File::open(snapshot_lock_path(&config.directory))?;
                None
            }
        };
        let store = Self { config, writer };
        if access == StoreAccess::ReadWrite {
            store.prune()?;
        }
        Ok(store)
    }

    fn prune(&self) -> Result<(), StorageError> {
        let _boundary = exclusive_boundary(&self.config.directory)?;
        if let Some(retention) = self.config.retention_policy() {
            let cutoff = retention.cutoff().unix_timestamp();
            let max_segments = self
                .config
                .retention
                .as_ref()
                .and_then(|settings| settings.max_segments_per_cleanup)
                .map_or(usize::MAX, |limit| limit.get() as usize);
            for segment in list_segments(&self.config.directory)?
                .into_iter()
                .filter(|segment| segment.key.end <= cutoff)
                .take(max_segments)
            {
                segment.remove()?;
            }
        }
        Capacity::reserve(&self.config, 0)?;
        Ok(())
    }
}

impl Writer {
    fn append(&self, config: &NdjsonConfig, record: CapturedRequest) -> Result<(), StorageError> {
        let captured_at = capture_time(&record.captured_at)?;
        let key = SegmentKey::for_timestamp(
            captured_at.unix_timestamp(),
            config.segment_seconds.get().into(),
        );
        let line = appender::encode_line(&record)?;

        let mut current = self
            .current
            .lock()
            .map_err(|_| io::Error::other("NDJSON writer lock is poisoned"))?;
        let _boundary = exclusive_boundary(&config.directory)?;
        if let Some(retention) = config.retention_policy() {
            retention.check(captured_at)?;
        }
        Capacity::reserve(config, line.len() as u64)?;
        let previous = match current.as_ref() {
            Some(segment) if segment.key.in_window(key) => Some(segment.clone()),
            _ => list_segments(&config.directory)?
                .into_iter()
                .rev()
                .find(|segment| segment.key.in_window(key)),
        };
        let segment = match previous {
            Some(segment)
                if !segment.compressed()
                    && !segment.archive().try_exists()?
                    && repair_tail(&segment.path)?.is_some_and(|size| {
                        size == 0
                            || size.saturating_add(line.len() as u64)
                                <= config.max_segment_bytes.get()
                    }) =>
            {
                segment
            }
            Some(segment) => Segment::create(&config.directory, segment.key.next()?)?,
            None => Segment::create(&config.directory, key)?,
        };
        let rotated = current
            .as_ref()
            .is_none_or(|last| last.path != segment.path);
        NdjsonAppender::open(&segment.path)?.append_line(&line)?;
        *current = Some(segment);
        if rotated {
            let _ = self.compression.try_send(());
        }
        Ok(())
    }
}

impl CaptureStore for NdjsonStore {
    fn append(&self, record: CapturedRequest) -> BoxFuture<'_, Result<(), StorageError>> {
        Box::pin(async move {
            let writer = self.writer.as_ref().ok_or(StorageError::ReadOnly)?.clone();
            let config = self.config.clone();
            tokio::task::spawn_blocking(move || writer.append(&config, record)).await?
        })
    }

    fn scan(&self, filter: CaptureFilter) -> BoxFuture<'_, Result<CaptureStream, StorageError>> {
        let config = self.config.clone();
        Box::pin(scan_blocking(move |writer| {
            scan_store(&config, filter, writer)
        }))
    }
}

fn snapshot_lock_path(directory: &Path) -> PathBuf {
    directory.join(".snapshot.lock")
}

fn exclusive_boundary(directory: &Path) -> io::Result<File> {
    let file = fs::OpenOptions::new()
        .read(true)
        .write(true)
        .open(snapshot_lock_path(directory))?;
    FileExt::lock_exclusive(&file)?;
    Ok(file)
}

impl CaptureStore for NdjsonAppender {
    fn append(&self, record: CapturedRequest) -> BoxFuture<'_, Result<(), StorageError>> {
        let appender = self.clone();
        Box::pin(async move {
            Ok(tokio::task::spawn_blocking(move || appender.append(&record)).await??)
        })
    }

    fn scan(&self, filter: CaptureFilter) -> BoxFuture<'_, Result<CaptureStream, StorageError>> {
        let appender = self.clone();
        Box::pin(scan_blocking(move |mut writer| {
            let (file, end) = appender.snapshot_file()?;
            if writer.start() {
                scan_plain(file, end, &filter, filter.from(), &writer)?;
            }
            Ok(())
        }))
    }
}

impl From<AppendError> for StorageError {
    fn from(error: AppendError) -> Self {
        Self::Backend {
            backend: "NDJSON",
            source: Box::new(error),
        }
    }
}

fn open_private_file(path: &Path) -> std::io::Result<File> {
    let mut options = OpenOptions::new();
    options.read(true).write(true).create(true).truncate(false);
    #[cfg(unix)]
    {
        use std::os::unix::fs::OpenOptionsExt;
        options.mode(0o600);
    }
    let file = options.open(path)?;
    if !file.metadata()?.is_file() {
        return Err(std::io::Error::new(
            std::io::ErrorKind::InvalidInput,
            "expected a regular file",
        ));
    }
    #[cfg(unix)]
    {
        use std::os::unix::fs::PermissionsExt;
        file.set_permissions(std::fs::Permissions::from_mode(0o600))?;
    }
    Ok(file)
}
