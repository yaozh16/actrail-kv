//! 在 SQLite 内部选择更小的存储格式，并向扫描回调还原 JSON。
use std::{
    borrow::Cow,
    io::{self, Read},
};

use actrail_kv_storage::sqlite_plugin::ZstdFrame;
use rusqlite::types::ValueRef;

pub(super) enum Record {
    Text(String),
    Compressed(Vec<u8>),
}

impl Record {
    pub fn encode(json: String) -> io::Result<Self> {
        let size = json.len() as u64;
        if size <= ZstdFrame::MAX_RECORD {
            let mut bytes = Vec::new();
            ZstdFrame::encode(&mut json.as_bytes(), size, &mut bytes)?;
            if bytes.len() < json.len() {
                return Ok(Self::Compressed(bytes));
            }
        }
        Ok(Self::Text(json))
    }

    pub fn value(&self) -> &dyn rusqlite::ToSql {
        match self {
            Self::Text(json) => json,
            Self::Compressed(bytes) => bytes,
        }
    }

    pub fn len(&self) -> u64 {
        match self {
            Self::Text(json) => json.len() as u64,
            Self::Compressed(bytes) => bytes.len() as u64,
        }
    }

    pub fn decode(value: ValueRef<'_>) -> io::Result<Cow<'_, [u8]>> {
        match value {
            ValueRef::Text(bytes) => Ok(Cow::Borrowed(bytes)),
            ValueRef::Blob(bytes) => {
                let mut json = Vec::new();
                ZstdFrame::decoder(bytes)?
                    .take(ZstdFrame::MAX_RECORD + 1)
                    .read_to_end(&mut json)?;
                if json.len() as u64 > ZstdFrame::MAX_RECORD {
                    return Err(io::Error::new(
                        io::ErrorKind::InvalidData,
                        "oversized Zstd record",
                    ));
                }
                Ok(Cow::Owned(json))
            }
            _ => Err(io::Error::new(
                io::ErrorKind::InvalidData,
                "invalid SQLite record type",
            )),
        }
    }
}
