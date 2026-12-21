//! 通过分片身份与原始字节边界，在压缩替换前后读取同一个快照。
use std::{
    fs::File,
    io::{self, BufRead, BufReader, Read, Seek},
    path::Path,
};

use actrail_kv_artifacts::CapturedRequest;
use fs2::FileExt;
use time::OffsetDateTime;

use super::{
    segments::{committed_length, list_segments, Segment},
    snapshot_lock_path,
};
use crate::{
    compression::ZstdFrame, filter::capture_time, runtime::ScanWriter, CaptureFilter, NdjsonConfig,
    RetentionConfig, StorageError,
};

struct Snapshot {
    segment: Segment,
    length: u64,
}

impl Snapshot {
    fn capture(segment: Segment) -> io::Result<Self> {
        let mut file = File::open(&segment.path)?;
        let length = if segment.compressed() {
            ZstdFrame::content_size(file)?
        } else {
            committed_length(&mut file)?
        };
        Ok(Self { segment, length })
    }

    fn scan(
        self,
        filter: &CaptureFilter,
        start: Option<OffsetDateTime>,
        writer: &ScanWriter,
    ) -> Result<(), StorageError> {
        let mut compressed = self.segment.compressed();
        let file = File::open(&self.segment.path)
            .or_else(|error| {
                if !compressed && error.kind() == io::ErrorKind::NotFound {
                    // 发布时先生成压缩文件，再删除源文件。旧快照仍按原始长度截断。
                    compressed = true;
                    File::open(self.segment.archive())
                } else {
                    Err(error)
                }
            })
            .map_err(|error| match error.kind() {
                io::ErrorKind::NotFound => StorageError::SnapshotExpired,
                _ => error.into(),
            })?;
        if !compressed {
            return scan_plain(file, self.length, filter, start, writer);
        }

        let full_size = ZstdFrame::content_size(&file)?;
        let mut file = file;
        file.rewind()?;
        let mut decoded = ZstdFrame::decoder(file)?;
        scan_lines(&mut decoded, self.length, filter, start, writer, true)?;
        // 读完整帧时继续至 EOF，确保解码器检查帧尾校验和。
        if !writer.is_closed() && self.length == full_size && decoded.read(&mut [0])? != 0 {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "unexpected data after Zstd frame",
            )
            .into());
        }
        Ok(())
    }
}

pub(super) fn scan_store(
    config: &NdjsonConfig,
    filter: CaptureFilter,
    mut writer: ScanWriter,
) -> Result<(), StorageError> {
    let start = filter.start(config.retention_policy().map(RetentionConfig::cutoff));
    let snapshots = {
        let boundary = lock_snapshot(&config.directory)?;
        let mut snapshots = Vec::new();
        for segment in list_segments(&config.directory)? {
            if writer.is_closed() {
                return Ok(());
            }
            if segment.key.overlaps(start, filter.until()) {
                let snapshot = Snapshot::capture(segment)?;
                if snapshot.length > 0 || snapshot.segment.compressed() {
                    snapshots.push(snapshot);
                }
            }
        }
        drop(boundary);
        snapshots
    };
    if writer.start() {
        for snapshot in snapshots {
            if writer.is_closed() {
                break;
            }
            snapshot.scan(&filter, start, &writer)?;
        }
    }
    Ok(())
}

fn lock_snapshot(directory: &Path) -> io::Result<File> {
    let boundary = File::open(snapshot_lock_path(directory))?;
    FileExt::lock_shared(&boundary)?;
    Ok(boundary)
}

pub(super) fn scan_plain(
    mut file: File,
    length: u64,
    filter: &CaptureFilter,
    from: Option<OffsetDateTime>,
    writer: &ScanWriter,
) -> Result<(), StorageError> {
    file.rewind()?;
    scan_lines(file, length, filter, from, writer, false)
}

fn scan_lines(
    input: impl Read,
    length: u64,
    filter: &CaptureFilter,
    from: Option<OffsetDateTime>,
    writer: &ScanWriter,
    compressed: bool,
) -> Result<(), StorageError> {
    let mut reader = BufReader::new(input.take(length));
    let mut line = Vec::new();
    while !writer.is_closed() {
        line.clear();
        let limit = if compressed {
            ZstdFrame::MAX_RECORD + 1
        } else {
            u64::MAX
        };
        if reader.by_ref().take(limit).read_until(b'\n', &mut line)? == 0 {
            if reader.get_ref().limit() == 0 {
                break;
            }
            return Err(incomplete(compressed));
        }
        if line.last() != Some(&b'\n') {
            return Err(incomplete(compressed));
        }
        let record: CapturedRequest = serde_json::from_slice(&line)?;
        if filter
            .session_key()
            .is_some_and(|session| record.session_key.as_deref() != Some(session))
        {
            continue;
        }
        let captured_at = capture_time(&record.captured_at)?;
        if from.is_some_and(|from| captured_at < from)
            || filter.until().is_some_and(|until| captured_at >= until)
        {
            continue;
        }
        if !writer.send(record) {
            break;
        }
    }
    Ok(())
}

fn incomplete(compressed: bool) -> StorageError {
    if compressed {
        io::Error::new(
            io::ErrorKind::InvalidData,
            "invalid compressed NDJSON segment",
        )
        .into()
    } else {
        StorageError::SnapshotExpired
    }
}
