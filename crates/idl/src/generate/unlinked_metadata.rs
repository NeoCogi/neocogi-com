//! Per-output value definitions used by finite interface descriptions.

use super::*;
use crate::ModuleName;
use std::collections::BTreeMap;

/// The same closed value can be supplied by multiple concrete Rust projections.
type Projection<'a> = (&'a ModuleName, &'a str, String);

/// Collects exact supplying bindings, independently of each interface's member order.
#[derive(Default)]
pub(super) struct Definitions<'a> {
    /// Stable map order for emission, with identifiers assigned at first reference.
    by_projection: BTreeMap<Projection<'a>, (usize, ResolvedDeclaration<'a>)>,
}

impl<'a> Definitions<'a> {
    /// Reuses a private constant for the selected declaration and public Rust path.
    pub(super) fn member(&mut self, graph: &Generation<'a>, value: ResolvedDeclaration<'a>) -> Result<Ident, GenerateError> {
        let name = value.declaration.name.as_str();
        let rust_path = public_rust_path(graph, value.module, name)?;
        let next = self.by_projection.len();
        let (index, _) = self.by_projection.entry((&value.module.source.name, name, rust_path)).or_insert((next, value));
        definition_name(*index)
    }

    /// Appends one initializer per projection, with the defining fields' origins.
    pub(super) fn emit(
        self,
        graph: &Generation<'a>,
        source: &mut String,
        mut map: Option<&mut crate::RustSourceMap>,
        mut offset: usize,
    ) -> Result<(), GenerateError> {
        let nc = &graph.support;
        for ((_, _, rust_path), (index, value)) in self.by_projection {
            let name = definition_name(index)?;
            let descriptor = value_metadata(graph, value.module, value.declaration, &rust_path, false)?;
            let fragment = format_rust(quote! {
                #[allow(non_upper_case_globals)]
                const #name: #nc::idl_metadata::TypeMetadata = #descriptor;
            })?;
            source.push('\n');
            if let Some(map) = map.as_deref_mut() {
                offset += 1;
                mapping::map_reflected_definition(&fragment, offset, value.declaration, declaration_origin(graph, value.declaration), map)?;
                offset += fragment.lines().count();
            }
            source.push_str(&fragment);
        }
        Ok(())
    }
}

/// A digit after the reserved prefix distinguishes this from any linked definition.
fn definition_name(index: usize) -> Result<Ident, GenerateError> {
    metadata_definition_ident(&format!("{index}_unlinked"))
}
