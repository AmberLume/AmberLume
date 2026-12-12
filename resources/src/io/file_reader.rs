use crate::io::file_bytes::FileBytes;
use anyhow::Result;
use std::path::{Path, PathBuf};

pub trait FileReader: Send + Sync {
    fn list_files(&self) -> Vec<PathBuf>;

    fn open(&self, path: &Path) -> Result<Box<dyn FileBytes>>;
}
