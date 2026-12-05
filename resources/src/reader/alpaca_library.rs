use crate::io::file_bytes_source::FileBytesSource;
use crate::io::file_reader::FileReader;
use alpaca::alpaca::index_entry::IndexEntry;
use alpaca::unpacker::alpaca_reader::AlpacaReader;
use anyhow::Result;
use std::collections::HashMap;
use std::sync::Arc;
use logger::info;
use resource_data::resource_key::ResourceKey;
use crate::reader::resource_entry_index::ResourceEntryIndex;
use crate::reader::resource_reader::ResourceReader;

pub struct AlpacaLibrary {
    alpacas: Vec<AlpacaReader>,

    key_indices: HashMap<ResourceKey, ResourceEntryIndex>,
}

impl AlpacaLibrary {
    pub fn new(file_reader: Arc<dyn FileReader>) -> Result<Self> {
        let files = file_reader.list_files();

        let mut alpacas = Vec::with_capacity(files.len());
        let mut key_indices = HashMap::new();

        for (index, file) in files.iter().enumerate() {
            info!("Indexing {}...", file.display());

            let asset = file_reader.open(file)?;
            let alpaca_reader = AlpacaReader::parse(Box::new(FileBytesSource::new(asset)))?;

            Self::index_resource_entries(index, &mut key_indices, alpaca_reader.entries());

            alpacas.push(alpaca_reader);
        }

        Ok(Self {
            alpacas,

            key_indices,
        })
    }

    fn index_resource_entries(
        alpaca_index: usize,
        key_indices: &mut HashMap<ResourceKey, ResourceEntryIndex>,
        entries: &[IndexEntry],
    ) {
        for (entry_index, entry) in entries.iter().enumerate() {
            info!("Found: {:#?}", entry);

            key_indices.insert(ResourceKey::new(entry.key), ResourceEntryIndex::new(alpaca_index, entry_index));
        }
    }
}

impl ResourceReader for AlpacaLibrary {
    fn get_resource(&self, key: ResourceKey) -> Result<&[u8]> {
        let resource_entry_index = self
            .key_indices
            .get(&key)
            .unwrap_or_else(|| panic!("Can't find requested resource key: {:016x}", key.value));

        let alpaca = &self.alpacas[resource_entry_index.alpaca_index];
        let entry = &alpaca.entries()[resource_entry_index.entry_index];

        alpaca.read_slice(entry)
    }
}
