use crate::alpaca::alpaca_header::AlpacaHeader;
use crate::alpaca::index_entry::IndexEntry;
use anyhow::Result;
use bytemuck::cast_slice;
use std::fs::{File, OpenOptions};
use std::io::{Seek, SeekFrom, Write};
use std::path::{Path, PathBuf};

pub struct AlpacaWriter {
    pub name: String,
    pub path: PathBuf,
    pub align: u64,

    file: File,
    entries: Vec<IndexEntry>,
}

impl AlpacaWriter {
    const EXTENSION: &'static str = "alpaca";

    pub fn create(name: &str, path: &Path, align: u64) -> Result<Self> {
        let file_name = format!("{}.{}", name, Self::EXTENSION);
        let mut file = OpenOptions::new()
            .read(true)
            .write(true)
            .create(true)
            .open(&path.join(file_name))?;

        file.seek(SeekFrom::Start(AlpacaHeader::SIZE))?;

        Ok(Self {
            name: name.to_string(),
            path: path.to_path_buf(),
            align,

            file,
            entries: Vec::new(),
        })
    }

    pub fn push(&mut self, key: u64, data: &[u8]) -> Result<()> {
        let offset = Self::align_offset(self.file.stream_position()?, self.align);

        self.file.seek(SeekFrom::Start(offset))?;
        self.file.write_all(&data)?;

        let entry = IndexEntry {
            key,
            offset,
            size: data.len() as u64,
        };

        self.entries.push(entry);

        Ok(())
    }

    pub fn pack(&mut self) -> Result<()> {
        let (index_offset, index_size) = self.write_index()?;

        self.write_header(index_offset, index_size)?;

        Ok(())
    }

    fn write_index(&mut self) -> Result<(u64, u64)> {
        let index_offset = Self::align_offset(self.file.stream_position()?, self.align);
        self.file.seek(SeekFrom::Start(index_offset))?;

        let index_bytes: &[u8] = cast_slice(&self.entries);
        self.file.write_all(index_bytes)?;

        let index_size = index_bytes.len() as u64;

        Ok((index_offset, index_size))
    }

    fn write_header(&mut self, index_offset: u64, index_size: u64) -> Result<()> {
        let header = AlpacaHeader::new(index_offset, index_size);

        header.write(&mut self.file)?;

        Ok(())
    }

    #[inline]
    fn align_offset(offset: u64, align: u64) -> u64 {
        (offset + align - 1) & !(align - 1)
    }
}
