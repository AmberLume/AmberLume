use alpaca::unpacker::asset_data::AssetData;
use crate::io::file_bytes::FileBytes;

pub struct FileBytesSource {
    asset: Box<dyn FileBytes>,
}

impl FileBytesSource {
    pub fn new(asset: Box<dyn FileBytes>) -> Self {
        Self { asset }
    }
}

impl AssetData for FileBytesSource {
    fn bytes(&self) -> &[u8] {
        self.asset.bytes()
    }
}
