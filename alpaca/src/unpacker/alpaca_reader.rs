use crate::alpaca::alpaca_header::AlpacaHeader;
use crate::alpaca::index_entry::IndexEntry;
use anyhow::Result;
use bytemuck::cast_slice;
use crate::unpacker::asset_data::AssetData;

pub struct AlpacaReader {
    header: AlpacaHeader,

    asset: Box<dyn AssetData>,
}

impl AlpacaReader {
    pub fn parse(asset: Box<dyn AssetData>) -> Result<Self> {
        let bytes = asset.bytes();

        let header_slice = &bytes[0..AlpacaHeader::SIZE as usize];
        let header = AlpacaHeader::read(&header_slice)?;

        Ok(Self { header, asset })
    }

    pub fn entries(&self) -> &[IndexEntry] {
        let bytes = self.asset.bytes();

        let slice_start = self.header.index_offset as usize;
        let slice_end = (self.header.index_offset + self.header.index_size) as usize;

        cast_slice(&bytes[slice_start..slice_end])
    }

    pub fn read_slice(&self, entry: &IndexEntry) -> Result<&[u8]> {
        let bytes = self.asset.bytes();
        let slice_data = &bytes[entry.offset as usize..(entry.offset + entry.size) as usize];

        Ok(slice_data)
    }
}
