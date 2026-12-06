use crate::alpaca::alpaca_header::AlpacaHeader;
use crate::alpaca::index_entry::IndexEntry;
use anyhow::Result;
use bytemuck::cast_slice;

pub struct AlpacaReader {
    header: AlpacaHeader,

    bytes: &'static [u8],
}

impl AlpacaReader {
    pub fn parse(bytes: &'static [u8]) -> Result<Self> {
        let header_slice = &bytes[0..AlpacaHeader::SIZE as usize];
        let header = AlpacaHeader::read(&header_slice)?;

        Ok(Self { header, bytes })
    }

    pub fn entries(&self) -> &[IndexEntry] {
        let slice_start = self.header.index_offset as usize;
        let slice_end = (self.header.index_offset + self.header.index_size) as usize;

        cast_slice(&self.bytes[slice_start..slice_end])
    }

    pub fn read_slice(&self, entry: &IndexEntry) -> Result<&'static [u8]> {
        let bytes = self.bytes;
        let slice_data = &bytes[entry.offset as usize..(entry.offset + entry.size) as usize];

        Ok(slice_data)
    }
}
