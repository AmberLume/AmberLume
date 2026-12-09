use crate::cargo_metadata::metadata::Metadata;
use crate::cargo_metadata::package::Package;
use anyhow::{bail, Result};
use serde_json::from_slice;
use std::path::Path;
use std::process::{Command, Stdio};

pub fn packages(root: &Path) -> Result<Vec<Package>> {
    let output = Command::new("cargo")
        .args(["metadata", "--format-version", "1", "--no-deps", "--manifest-path"])
        .arg(root.join("Cargo.toml"))
        .stderr(Stdio::inherit())
        .output()?;

    if !output.status.success() {
        bail!("cargo metadata failed with exit status {}", output.status);
    }

    let metadata: Metadata = from_slice(&output.stdout)?;

    Ok(metadata.packages)
}
