//! 统一采集记录与分片的 Zstd 帧格式、原始长度和解压窗口。
use std::io::{self, Read, Write};

pub struct ZstdFrame;

impl ZstdFrame {
    const LEVEL: i32 = 3;
    // 大于常规分片的单条 SDK 记录可沿用未压缩格式，避免解压时分配无界缓冲区。
    pub const MAX_RECORD: u64 = 64 * 1024 * 1024;

    pub fn encode(input: &mut impl Read, size: u64, output: impl Write) -> io::Result<()> {
        let mut encoder = zstd::Encoder::new(output, Self::LEVEL)?;
        encoder.include_checksum(true)?;
        encoder.set_pledged_src_size(Some(size))?;
        io::copy(input, &mut encoder)?;
        encoder.finish()?;
        Ok(())
    }

    pub fn decoder(input: impl Read) -> io::Result<impl Read> {
        let mut decoder = zstd::Decoder::new(input)?;
        decoder.window_log_max(23)?;
        Ok(decoder)
    }

    #[cfg(feature = "ndjson")]
    pub(crate) fn content_size(input: impl Read) -> io::Result<u64> {
        // Zstd 帧头最长 18 字节。读取快照时无需展开整个分片。
        let mut header = Vec::with_capacity(18);
        input.take(18).read_to_end(&mut header)?;
        zstd::zstd_safe::get_frame_content_size(&header)
            .ok()
            .flatten()
            .ok_or_else(|| io::Error::new(io::ErrorKind::InvalidData, "missing Zstd frame size"))
    }
}
