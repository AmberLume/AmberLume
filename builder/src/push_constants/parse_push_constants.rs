use crate::push_constants::push_constant_field::PushConstantField;
use crate::push_constants::push_constant_kind::PushConstantKind;
use crate::push_constants::push_constants_description::PushConstantsDescription;
use crate::push_constants::reflection::Reflection;
use anyhow::{bail, Result};
use serde_json::from_slice;

pub(crate) fn parse_push_constants(reflection: &[u8]) -> Result<Vec<PushConstantsDescription>> {
    let reflection: Reflection = from_slice(reflection)?;

    let mut descriptions = Vec::new();

    for parameter in &reflection.parameters {
        let push_constant = parameter
            .binding
            .as_ref()
            .is_some_and(|binding| binding.kind == "pushConstantBuffer");

        if !push_constant {
            continue;
        }

        let Some(element_type) = &parameter.parameter_type.element_type else {
            bail!("push constants '{}' have no struct", parameter.name);
        };

        let wrapped = element_type
            .fields
            .iter()
            .any(|field| matches!(field.field_type.name.as_deref(), Some("ReadBuffer" | "ReadWriteBuffer")));

        if !wrapped {
            continue;
        }

        let Some(name) = &element_type.name else {
            bail!("the struct of push constants '{}' has no name", parameter.name);
        };

        let mut fields = Vec::new();

        for field in &element_type.fields {
            let field_type = &field.field_type;

            let kind = match (field_type.kind.as_str(), field_type.name.as_deref(), field_type.scalar_type.as_deref()) {
                ("struct", Some("ReadBuffer"), _) => PushConstantKind::ReadBuffer,
                ("struct", Some("ReadWriteBuffer"), _) => PushConstantKind::ReadWriteBuffer,
                ("scalar", _, Some("uint32")) => PushConstantKind::U32,
                ("scalar", _, Some("float32")) => PushConstantKind::F32,
                _ => bail!("'{}.{}' is neither a ReadBuffer, a ReadWriteBuffer, a uint nor a float", name, field.name),
            };

            let Some(binding) = &field.binding else {
                bail!("'{}.{}' has no offset", name, field.name);
            };

            fields.push(PushConstantField {
                name: field.name.clone(),
                kind,
                offset: binding.offset,
            });
        }

        let stages = reflection
            .entry_points
            .iter()
            .filter(|entry_point| entry_point.bindings.iter().any(|binding| binding.name == parameter.name))
            .map(|entry_point| entry_point.stage.clone())
            .collect();

        descriptions.push(PushConstantsDescription {
            name: name.clone(),
            fields,
            stages,
        });
    }

    Ok(descriptions)
}
