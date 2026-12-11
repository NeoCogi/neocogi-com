//! Per-output static records used by finite interface descriptions.

use super::*;
use crate::ModuleName;
use std::collections::BTreeMap;

/// The same closed value can be supplied by multiple concrete Rust projections.
type Projection<'a> = (&'a ModuleName, &'a str, String);

/// Collects exact supplying bindings, independently of each interface's list order.
#[derive(Default)]
pub(super) struct Definitions<'a> {
    /// Stable map order for emission, with identifiers assigned at first reference.
    values: BTreeMap<Projection<'a>, (usize, ResolvedDeclaration<'a>)>,
    /// One block per concrete interface projection in the bound supplying scope.
    /// Method records contain IDs and passing shapes and carry no Rust paths.
    methods: BTreeMap<(&'a ModuleName, &'a str), (usize, ResolvedDeclaration<'a>)>,
}

impl<'a> Definitions<'a> {
    /// Reuses a private value record for the selected declaration and public Rust path.
    pub(super) fn value(&mut self, graph: &Generation<'a>, value: ResolvedDeclaration<'a>) -> Result<Ident, GenerateError> {
        let name = value.declaration.name.as_str();
        let rust_path = public_rust_path(graph, value.module, name)?;
        let next = self.values.len();
        let (index, _) = self.values.entry((&value.module.source.name, name, rust_path)).or_insert((next, value));
        metadata_definition_ident(&format!("{index}_unlinked"))
    }

    /// Refers to a supplying interface's static rows in its authored method order.
    pub(super) fn methods(&mut self, owner: ResolvedDeclaration<'a>, count: usize) -> Result<impl Iterator<Item = TokenStream>, GenerateError> {
        let projection = (&owner.module.source.name, owner.declaration.name.as_str());
        let next = self.methods.len();
        let (index, _) = self.methods.entry(projection).or_insert((next, owner));
        let name = method_definition_name(*index)?;
        Ok((0..count).map(move |ordinal| {
            let ordinal = Literal::usize_unsuffixed(ordinal);
            quote! { &self::#name[#ordinal] }
        }))
    }

    /// Emits the statics once and maps their rows to their supplying declarations.
    pub(super) fn emit(
        self,
        graph: &Generation<'a>,
        source: &mut String,
        mut map: Option<&mut crate::RustSourceMap>,
        mut offset: usize,
    ) -> Result<(), GenerateError> {
        let nc = &graph.support;
        for ((_, _, rust_path), (index, value)) in self.values {
            let name = metadata_definition_ident(&format!("{index}_unlinked"))?;
            let descriptor = value_metadata(graph, value.module, value.declaration, &rust_path, false)?;
            let fragment = format_rust(quote! {
                #[allow(non_upper_case_globals)]
                static #name: #nc::idl_metadata::TypeMetadata = #descriptor;
            })?;
            source.push('\n');
            if let Some(map) = map.as_deref_mut() {
                offset += 1;
                mapping::map_reflected_definition(&fragment, offset, value.declaration, declaration_origin(graph, value.declaration), map)?;
                offset += fragment.lines().count();
            }
            source.push_str(&fragment);
        }
        for (_, (index, owner)) in self.methods {
            let name = method_definition_name(index)?;
            let DeclarationKind::Interface(interface) = &owner.declaration.kind else {
                unreachable!("pooled methods are supplied by interfaces");
            };
            let rows = method_metadata::descriptions(graph, owner, interface)?;
            let count = Literal::usize_unsuffixed(rows.len());
            let fragment = format_rust(quote! {
                #[allow(non_upper_case_globals)]
                static #name: [#nc::idl_metadata::MethodMetadata; #count] = [#(#rows),*];
            })?;
            source.push('\n');
            if let Some(map) = map.as_deref_mut() {
                offset += 1;
                mapping::map_reflected_methods(&fragment, offset, interface, declaration_origin(graph, owner.declaration), map)?;
                offset += fragment.lines().count();
            }
            source.push_str(&fragment);
        }
        Ok(())
    }
}

/// Starts with a digit within the reserved suffix namespace, as unlinked values do.
fn method_definition_name(index: usize) -> Result<Ident, GenerateError> {
    metadata_definition_ident(&format!("{index}_methods"))
}
