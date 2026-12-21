//! 单写入端在后台压缩封口分片，短暂持锁发布并恢复中断的文件替换。
use std::{
    collections::HashMap,
    fs::{self, File},
    io::{self, BufRead, BufReader, Read, Seek},
    path::{Path, PathBuf},
    time::Duration,
};

use time::OffsetDateTime;
use tokio::sync::mpsc;

use super::{
    exclusive_boundary,
    segments::{list_segments, repair_tail, Segment},
};
use crate::{compression::ZstdFrame, NdjsonConfig};

const TEMP_PREFIX: &str = ".actrail-zstd-";

pub(super) struct Archiver {
    directory: PathBuf,
    owner: mpsc::WeakSender<()>,
    unchanged: HashMap<PathBuf, u64>,
}

impl Archiver {
    pub fn start(config: &NdjsonConfig) -> io::Result<mpsc::Sender<()>> {
        let directory = config.directory.clone();
        // 持有写入租约，其他写入端不会再发布临时文件。
        {
            let _lock = exclusive_boundary(&directory)?;
            Self::recover(&directory)?;
        }
        let (notify, mut events) = mpsc::channel(1);
        let worker = Self {
            directory,
            owner: notify.downgrade(),
            unchanged: HashMap::new(),
        };
        let period = Duration::from_secs(
            config
                .retention
                .as_ref()
                .and_then(|r| r.cleanup_interval_seconds)
                .map_or(60, |s| s.get() as u64),
        );
        // 轮转事件可以合并。即使未启用过期清理，仍要封口已经结束的时间窗口。
        tokio::spawn(async move {
            let mut worker = worker;
            loop {
                let task = tokio::task::spawn_blocking(move || {
                    if let Err(error) = worker.sweep() {
                        eprintln!("NDJSON compression failed: {error}");
                    }
                    worker
                });
                match task.await {
                    Ok(next) => worker = next,
                    Err(error) => {
                        eprintln!("NDJSON compression worker stopped: {error}");
                        break;
                    }
                }
                if matches!(tokio::time::timeout(period, events.recv()).await, Ok(None)) {
                    break;
                }
            }
        });
        Ok(notify)
    }

    fn recover(directory: &Path) -> io::Result<()> {
        for entry in fs::read_dir(directory)? {
            let entry = entry?;
            if entry.file_type()?.is_file()
                && entry
                    .file_name()
                    .to_string_lossy()
                    .strip_prefix(TEMP_PREFIX)
                    .is_some_and(|id| {
                        id.len() == 12 && id.bytes().all(|c| c.is_ascii_alphanumeric())
                    })
            {
                fs::remove_file(entry.path())?;
            }
        }
        for segment in list_segments(directory)?
            .into_iter()
            .filter(Segment::compressed)
        {
            let source = segment.path.with_extension("");
            if source.try_exists()? {
                // 只回收与已发布版本一致的旧副本，保留异常分歧供恢复。
                let mut original = File::open(&source)?;
                let mut decoded = ZstdFrame::decoder(File::open(&segment.path)?)?;
                let mut expected = [0; 16384];
                let mut actual = [0; 16384];
                loop {
                    let count = original.read(&mut expected)?;
                    if count == 0 {
                        break;
                    }
                    decoded.read_exact(&mut actual[..count])?;
                    if actual[..count] != expected[..count] {
                        return Err(io::Error::new(
                            io::ErrorKind::InvalidData,
                            "NDJSON archive differs from source",
                        ));
                    }
                }
                if decoded.read(&mut actual)? != 0 {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "NDJSON archive exceeds source",
                    ));
                }
                fs::remove_file(source)?;
            }
        }
        Ok(())
    }

    fn sweep(&mut self) -> io::Result<()> {
        let segments = {
            let _lock = exclusive_boundary(&self.directory)?;
            list_segments(&self.directory)?
        };
        // 不再压缩已确定无收益且长度未变的分片，淘汰后丢弃缓存。
        let previous = std::mem::take(&mut self.unchanged);
        let now = OffsetDateTime::now_utc().unix_timestamp();
        for (index, segment) in segments.iter().enumerate() {
            if self.owner.strong_count() == 0 {
                break;
            }
            let rotated = segments
                .get(index + 1)
                .is_some_and(|next| next.key.in_window(segment.key));
            if !segment.compressed() && (rotated || segment.key.end <= now) {
                if let Some(&length) = previous.get(&segment.path) {
                    if fs::metadata(&segment.path).is_ok_and(|meta| meta.len() == length) {
                        self.unchanged.insert(segment.path.clone(), length);
                        continue;
                    }
                }
                if let Err(error) = self.compress(segment) {
                    eprintln!(
                        "NDJSON compression of {} failed: {error}",
                        segment.path.display()
                    );
                }
            }
        }
        Ok(())
    }

    fn compress(&mut self, segment: &Segment) -> io::Result<()> {
        let (mut source, length) = {
            let _lock = exclusive_boundary(&self.directory)?;
            if self.owner.strong_count() == 0 {
                return Ok(());
            }
            let Some(length) = repair_tail(&segment.path)? else {
                return Ok(());
            };
            if length == 0 {
                return Ok(());
            }
            (File::open(&segment.path)?, length)
        };
        // 只处理捕获的已提交范围。其间发生的追加或淘汰会阻止本次发布。
        let mut tmp = tempfile::Builder::new()
            .prefix(TEMP_PREFIX)
            .rand_bytes(12)
            .tempfile_in(&self.directory)?;
        ZstdFrame::encode(&mut source.by_ref().take(length), length, tmp.as_file_mut())?;
        if tmp.as_file().metadata()?.len() >= length {
            self.unchanged.insert(segment.path.clone(), length);
            return Ok(());
        }
        tmp.as_file_mut().rewind()?;
        let mut decoder = BufReader::new(ZstdFrame::decoder(tmp.as_file())?);
        let mut total = 0;
        loop {
            let bytes = decoder.skip_until(b'\n')? as u64;
            if bytes == 0 {
                break;
            }
            if bytes > ZstdFrame::MAX_RECORD + 1 {
                self.unchanged.insert(segment.path.clone(), length);
                // 超大单行继续使用普通分片，不改变现有 SDK 的输入限制。
                return Ok(());
            }
            total += bytes;
        }
        drop(decoder);
        if total != length {
            return Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "Zstd verification failed",
            ));
        }
        tmp.as_file().sync_all()?;

        let _lock = exclusive_boundary(&self.directory)?;
        if self.owner.strong_count() == 0
            || !segment.path.try_exists()?
            || fs::metadata(&segment.path)?.len() != length
        {
            return Ok(());
        }
        // 同目录重命名完成后再移除原文件，读者始终有一个可用路径。
        tmp.persist_noclobber(segment.archive())
            .map_err(|error| error.error)?;
        #[cfg(unix)]
        File::open(&self.directory)?.sync_all()?;
        fs::remove_file(&segment.path)
    }
}
