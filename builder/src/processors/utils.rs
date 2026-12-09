use crate::build_target::BuildTarget;
use std::path::PathBuf;

pub fn resource_path(build_target: &BuildTarget, name: &str, extension: &str) -> PathBuf {
    PathBuf::from(&build_target.package)
        .join(&build_target.relative)
        .join(name)
        .with_added_extension(extension)
}
