use crate::build_paths::BuildPaths;
use crate::cargo_metadata::Package;
use crate::push_constants::parse_push_constants::parse_push_constants;
use crate::push_constants::push_constant_kind::PushConstantKind;
use crate::push_constants::push_constants_description::PushConstantsDescription;
use anyhow::{bail, Context, Result};
use std::collections::BTreeMap;
use std::fs::{create_dir_all, read, remove_dir_all, remove_file, write};
use walkdir::WalkDir;

const ADDRESS_SIZE: u64 = 8;
const U32_SIZE: u64 = 4;
const F32_SIZE: u64 = 4;

pub fn generate_push_constants(paths: &BuildPaths, packages: &[Package]) -> Result<()> {
    for package in packages {
        let package_dir = paths.generated.join(&package.name);
        let index_file = package_dir.join("push_constants.rs");
        let push_constants_dir = package_dir.join("push_constants");

        if index_file.exists() {
            remove_file(&index_file)?;
        }

        if push_constants_dir.exists() {
            remove_dir_all(&push_constants_dir)?;
        }

        let descriptions = collect_descriptions(paths, &package.name)?;

        if descriptions.is_empty() {
            continue;
        }

        create_dir_all(&push_constants_dir)?;

        let mut modules = String::new();
        let mut exports = String::new();

        for description in descriptions.values() {
            let module = snake_case(&description.name);

            write(push_constants_dir.join(format!("{module}.rs")), struct_source(description)?)?;

            modules.push_str(&format!("mod {module} {{\n    include!(\"push_constants/{module}.rs\");\n}}\n\n"));
            exports.push_str(&format!("pub use {module}::{};\n", description.name));
        }

        write(&index_file, modules + &exports)?;
    }

    Ok(())
}

fn collect_descriptions(paths: &BuildPaths, package: &str) -> Result<BTreeMap<String, PushConstantsDescription>> {
    let mut descriptions: BTreeMap<String, PushConstantsDescription> = BTreeMap::new();

    for entry in WalkDir::new(paths.intermediate.join(package)).into_iter().filter_map(|entry| entry.ok()) {
        let reflection_file = entry.path();

        if reflection_file.extension().is_none_or(|extension| extension != "json") {
            continue;
        }

        let parsed = parse_push_constants(&read(reflection_file)?)
            .with_context(|| format!("{}", reflection_file.display()))?;

        for description in parsed {
            match descriptions.get_mut(&description.name) {
                Some(collected) if collected.fields == description.fields => collected.stages.extend(description.stages),
                Some(_) => bail!(
                    "{}: '{}' declares other fields than the push constants of the same name in another shader",
                    reflection_file.display(),
                    description.name,
                ),
                None => {
                    descriptions.insert(description.name.clone(), description);
                }
            }
        }
    }

    Ok(descriptions)
}

fn struct_source(description: &PushConstantsDescription) -> Result<String> {
    let name = &description.name;

    let graphics = description.stages.iter().all(|stage| stage == "vertex" || stage == "fragment");
    let compute = description.stages.iter().all(|stage| stage == "compute");

    if graphics == compute {
        bail!("'{}' is used by {:?}, push constants serve either graphics or compute", name, description.stages);
    }

    let mut fields = String::new();
    let mut accesses = String::new();
    let mut data = String::new();
    let mut size = 0;

    for field in &description.fields {
        let field_name = &field.name;
        let start = field.offset;

        let access = match (&field.kind, graphics) {
            (PushConstantKind::ReadBuffer, true) => Some("GraphicsRead"),
            (PushConstantKind::ReadBuffer, false) => Some("ComputeRead"),
            (PushConstantKind::ReadWriteBuffer, true) => bail!("'{}.{}' is written by graphics stages, BufferAccess has no graphics write", name, field_name),
            (PushConstantKind::ReadWriteBuffer, false) => Some("ComputeWrite"),
            (PushConstantKind::U32, _) => None,
            (PushConstantKind::F32, _) => None,
        };

        let end = match access {
            Some(access) => {
                let end = start + ADDRESS_SIZE;

                fields.push_str(&format!("    pub {field_name}: &'a BufferSlice<R>,\n"));
                accesses.push_str(&format!(
                    "        self.{field_name}.buffer().access(command_buffer, self.{field_name}.offset(), self.{field_name}.size(), BufferAccess::{access});\n"
                ));
                data.push_str(&format!(
                    "        data[{start}..{end}].copy_from_slice(bytes_of(&(self.{field_name}.buffer().address() + self.{field_name}.offset())));\n"
                ));

                end
            }
            None => {
                let (scalar, scalar_size) = match field.kind {
                    PushConstantKind::F32 => ("f32", F32_SIZE),
                    _ => ("u32", U32_SIZE),
                };

                let end = start + scalar_size;

                fields.push_str(&format!("    pub {field_name}: {scalar},\n"));
                data.push_str(&format!("        data[{start}..{end}].copy_from_slice(bytes_of(&self.{field_name}));\n"));

                end
            }
        };

        size = end;
    }

    Ok(format!(
        "use bytemuck::bytes_of;
use render_graph::BufferSlice;
use rhi::{{Buffer, BufferAccess, PushConstants, Rhi}};

pub struct {name}<'a, R: Rhi> {{
{fields}}}

impl<R: Rhi> PushConstants<R> for {name}<'_, R> {{
    fn access(&self, command_buffer: &mut R::CommandBuffer) {{
{accesses}    }}

    fn data(&self) -> impl AsRef<[u8]> {{
        let mut data = [0; {size}];

{data}
        data
    }}
}}
"
    ))
}

fn snake_case(name: &str) -> String {
    let mut snake = String::new();

    for (index, character) in name.chars().enumerate() {
        if character.is_uppercase() && index > 0 {
            snake.push('_');
        }

        snake.extend(character.to_lowercase());
    }

    snake
}
