use std::collections::HashMap;
use std::fs::{create_dir_all, write};
use std::path::{Path, PathBuf};
use anyhow::Result;
use crate::resource_key::resource_key;

const INDENT: &str = "    ";
const GROUP_DEPTH: usize = 3;

pub struct Category {
    pub module: &'static str,
    pub handle: &'static str,
    pub files: Vec<PathBuf>,
}

pub fn generate_manifest(generated_dir: &Path, package: &str, categories: &[Category]) -> Result<()> {
    let manifest_dir = generated_dir.join(package);

    let mut source = String::new();

    for category in categories {
        let mut entries: Vec<(Vec<String>, String, u64)> = category.files
            .iter()
            .map(|path| (module_path(path), constant_name(path), resource_key(path).value))
            .collect();

        entries.sort();
        disambiguate(&mut entries);

        write_module(&mut source, category.module, category.handle, 0, &entries);
        source.push('\n');
    }

    create_dir_all(&manifest_dir)?;
    write(manifest_dir.join("resources.rs"), source)?;

    Ok(())
}

fn write_module(source: &mut String, name: &str, handle: &str, depth: usize, entries: &[(Vec<String>, String, u64)]) {
    let indent = INDENT.repeat(depth);

    source.push_str(&format!("{}pub mod {} {{\n", indent, name));

    let split = entries.partition_point(|(modules, _, _)| modules.len() == depth);
    let (constants, nested) = entries.split_at(split);

    if !constants.is_empty() {
        source.push_str(&format!("{}{}use resources::{{{}, ResourceKey}};\n", indent, INDENT, handle));
        source.push('\n');
    }

    for (_, constant, key) in constants {
        source.push_str(&format!(
            "{}{}pub const {}: {} = {} {{ key: ResourceKey::new(0x{:016x}) }};\n",
            indent, INDENT, constant, handle, handle, key,
        ));
    }

    for group in nested.chunk_by(|a, b| a.0[depth] == b.0[depth]) {
        source.push('\n');
        write_module(source, &group[0].0[depth], handle, depth + 1, group);
    }

    source.push_str(&format!("{}}}\n", indent));
}

fn module_path(path: &Path) -> Vec<String> {
    path.parent()
        .unwrap()
        .iter()
        .skip(GROUP_DEPTH)
        .map(|directory| module_name(directory.to_str().unwrap()))
        .collect()
}

fn constant_name(path: &Path) -> String {
    let stem = path.file_stem().unwrap().to_str().unwrap();

    sanitize(stem, char::to_ascii_uppercase)
}

fn module_name(directory: &str) -> String {
    sanitize(directory, char::to_ascii_lowercase)
}

fn sanitize(value: &str, case: fn(&char) -> char) -> String {
    let mut result = String::with_capacity(value.len());

    for character in value.chars() {
        if character.is_ascii_alphanumeric() {
            result.push(case(&character));
        } else {
            result.push('_');
        }
    }

    if result.chars().next().map(|c| c.is_ascii_digit()).unwrap_or(true) {
        result.insert(0, '_');
    }

    result
}

fn disambiguate(entries: &mut [(Vec<String>, String, u64)]) {
    let mut counts: HashMap<(Vec<String>, String), usize> = HashMap::new();
    for (modules, name, _) in entries.iter() {
        *counts.entry((modules.clone(), name.clone())).or_insert(0) += 1;
    }

    let mut seen: HashMap<(Vec<String>, String), usize> = HashMap::new();
    for (modules, name, _) in entries.iter_mut() {
        let identity = (modules.clone(), name.clone());
        if counts[&identity] > 1 {
            let index = seen.entry(identity).or_insert(0);
            let suffixed = format!("{}_{}", name, index);
            *index += 1;
            *name = suffixed;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::{generate_manifest, Category};
    use crate::resource_key::resource_key;
    use std::env::temp_dir;
    use std::fs::{read_to_string, remove_dir_all};
    use std::path::PathBuf;

    #[test]
    fn a_package_shader_is_named_without_its_package_and_program_directories() {
        let generated_dir = temp_dir().join("builder_manifest_package_shader");
        let path = PathBuf::from("amber_lume/shaders/main/main.spv");
        let categories = [Category { module: "shaders", handle: "ShaderResource", files: vec![path.clone()] }];

        generate_manifest(&generated_dir, "amber_lume", &categories).unwrap();

        let source = read_to_string(generated_dir.join("amber_lume").join("resources.rs")).unwrap();
        remove_dir_all(&generated_dir).unwrap();

        assert!(source.contains(&format!(
            "pub const MAIN: ShaderResource = ShaderResource {{ key: ResourceKey::new(0x{:016x}) }};",
            resource_key(&path).value,
        )));
        assert!(!source.contains("pub mod main"));
    }
}
