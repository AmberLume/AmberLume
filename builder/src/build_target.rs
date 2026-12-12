use std::path::{Path, PathBuf};
use walkdir::WalkDir;

#[derive(Eq, PartialEq, Clone, Debug, Hash)]
pub struct BuildTarget {
    pub package: String,

    pub source: PathBuf,

    pub entry: PathBuf,

    pub name: String,
    pub extension: String,

    pub relative: PathBuf,

    pub destination: PathBuf,
}

impl BuildTarget {
    pub fn new(package: &str, source: &Path, destination: &Path, entry: &Path) -> Option<Self> {
        let entry = entry.to_path_buf();
        let source = source.to_path_buf();

        let name = entry.file_stem()?.to_str()?.to_string();
        let extension = entry.extension()?.to_str()?.to_string();

        let relative = entry.strip_prefix(&source).ok()?.parent()?.to_path_buf();

        Some(BuildTarget {
            package: package.to_string(),

            source,

            entry,

            name,
            extension,

            relative,

            destination: destination.to_path_buf(),
        })
    }

    pub fn to_relative(&self, entry: &PathBuf) -> Option<Self> {
        let entry = self.entry
            .parent().unwrap()
            .join(entry)
            .canonicalize().ok()?;

        Self::new(
            &self.package,
            &self.source,
            &self.destination,
            &entry,
        )
    }

    pub fn relative_full(&self) -> PathBuf {
        self.relative.join(&self.name).with_added_extension(&self.extension)
    }
}

pub fn targets_from(
    package: &str,
    source: &Path,
    source_dirs: &[&str],
    destination: &Path,
    extensions: &[&str],
) -> Vec<BuildTarget> {
    source_dirs.iter()
        .flat_map(|source_dir| {
            WalkDir::new(&source.join(source_dir))
                .into_iter()
                .filter_map(|entry| entry.ok())
                .filter(|entry| entry.file_type().is_file())
                .filter(|entry| {
                    entry.path()
                        .extension()
                        .and_then(|e| e.to_str())
                        .map(|e| extensions.contains(&e))
                        .unwrap_or(false)
                })
                .filter_map(|entry| {
                    BuildTarget::new(package, source, destination, &entry.path())
                })
                .collect::<Vec<_>>()
        })
        .collect::<Vec<_>>()
}
