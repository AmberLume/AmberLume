use crate::io::asset_bytes_source::AssetBytesSource;
use crate::io::io_provider::IOProvider;
use alpaca::alpaca::index_entry::IndexEntry;
use alpaca::unpacker::alpaca_reader::AlpacaReader;
use anyhow::Result;
use std::collections::HashMap;
use std::sync::Arc;
use logger::info;
use crate::handle::key_hash::key_hash;
use crate::reader::resource_entry_index::ResourceEntryIndex;
use crate::reader::resource_reader::ResourceReader;

pub struct AlpacaResourceReader {
    alpacas: Vec<AlpacaReader>,

    resource_indices: HashMap<String, ResourceEntryIndex>,
    key_indices: HashMap<u64, ResourceEntryIndex>,
}

impl AlpacaResourceReader {
    pub fn new(io_provider: Arc<dyn IOProvider>) -> Result<Self> {
        let files = io_provider.list_files();

        let mut alpacas = Vec::with_capacity(files.len());
        let mut resource_indices = HashMap::new();
        let mut key_indices = HashMap::new();

        for (index, file) in files.iter().enumerate() {
            info!("Indexing {}...", file.display());

            let asset = io_provider.open(file)?;
            let alpaca_reader = AlpacaReader::parse(Box::new(AssetBytesSource::new(asset)))?;

            Self::index_resource_entries(index, &mut resource_indices, &mut key_indices, &alpaca_reader.entries);

            alpacas.push(alpaca_reader);
        }

        Ok(Self {
            alpacas,

            resource_indices,
            key_indices,
        })
    }

    fn index_resource_entries(
        alpaca_index: usize,
        indices: &mut HashMap<String, ResourceEntryIndex>,
        key_indices: &mut HashMap<u64, ResourceEntryIndex>,
        entries: &[IndexEntry],
    ) {
        for (entry_index, entry) in entries.iter().enumerate() {
            info!("Found: {:#?}", entry);

            let resource_index_entry = ResourceEntryIndex::new(alpaca_index, entry_index);

            indices.insert(entry.name.clone(), resource_index_entry);
            key_indices.insert(key_hash(&entry.name), ResourceEntryIndex::new(alpaca_index, entry_index));
        }
    }
}

impl ResourceReader for AlpacaResourceReader {
    fn get_resource(&self, name: &str) -> Result<&[u8]> {
        let resource_entry_index = self
            .resource_indices
            .get(name)
            .expect(&format!("Can't find requested resource index: '{}'", name));

        let alpaca = &self.alpacas[resource_entry_index.alpaca_index];
        let entry = &alpaca.entries[resource_entry_index.entry_index];

        alpaca.read_slice(entry)
    }

    fn get_resource_by_key(&self, key: u64) -> Result<&[u8]> {
        let resource_entry_index = self
            .key_indices
            .get(&key)
            .unwrap_or_else(|| panic!("Can't find requested resource key: {:016x}", key));

        let alpaca = &self.alpacas[resource_entry_index.alpaca_index];
        let entry = &alpaca.entries[resource_entry_index.entry_index];

        alpaca.read_slice(entry)
    }
}
