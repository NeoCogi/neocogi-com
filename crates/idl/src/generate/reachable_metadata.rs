//! Bound reachable-definition discovery, separate from bounded Rust syntax emission.
use super::*;
use super::interface_metadata::InterfaceName;
use std::collections::{BTreeMap, BTreeSet};

/// Borrowed DFS requests preserve the supplying scope and first projection.
enum Work<'a> {
    /// Visit a bound declaration in its actual supplying module.
    Declaration(ResolvedDeclaration<'a>),
    /// Resolve a base after earlier local method and base work.
    Base {
        /// Module that supplied the base binding.
        module: &'a ResolvedModule,
        /// Bound name of the base projection.
        name: &'a NamedType,
    },
    /// Inspect a type expression in its supplying scope.
    Type {
        /// Module that supplied the field or call slot.
        module: &'a ResolvedModule,
        /// Bound expression, including any structural wrappers.
        ty: &'a IdlType,
    },
}

/// Callable targets ordered by canonical IID bytes.
type InterfaceNames<'a> = BTreeMap<[u8; 16], InterfaceName<'a>>;

/// Finds the interface's value definitions in canonical name order, preserving
/// its requesting-local or first supplying Rust projection for each definition.
pub(super) fn definitions<'a>(graph: &Generation<'a>, requested: ResolvedDeclaration<'a>) -> Result<Vec<ResolvedDeclaration<'a>>, GenerateError> {
    Ok(walk(graph, requested.module, vec![Work::Declaration(requested)], None)?.into_values().collect())
}

/// Emits a display catalog rooted in this ordinary module's declared metadata.
pub(super) fn module_names(graph: &Generation<'_>, module: &ResolvedModule) -> Result<TokenStream, GenerateError> {
    let work = module
        .source
        .declarations
        .iter()
        .rev()
        .map(|declaration| {
            let identity = module.declaration(&declaration.name).expect("resolved declaration identity");
            Work::Declaration(ResolvedDeclaration { module, declaration, identity })
        })
        .collect();
    let mut interfaces = InterfaceNames::new();
    let definitions = walk(graph, module, work, Some(&mut interfaces))?;
    let mut values = definitions.into_values().map(|value| value.identity).collect::<Vec<_>>();
    values.sort_unstable_by_key(|identity| identity.id.to_uuid_bytes());
    if let Some(pair) = values.windows(2).find(|pair| pair[0].id == pair[1].id) {
        return Err(GenerateError::new(format!(
            "conflicting value names {} and {} for {}",
            pair[0].qualified_name, pair[1].qualified_name, pair[0].id
        )));
    }

    let nc = &graph.support;
    let member = rust_ident(crate::metadata_names::MODULE_NAMES_MEMBER)?;
    let values = values.into_iter().map(|value| {
        let id = guid_literal(nc, value.id);
        let name = Literal::string(&value.qualified_name);
        quote! { (#id, #name) }
    });
    let interfaces = interfaces.into_values().map(|interface| {
        let identity = interface.identity_tokens(nc);
        let name = Literal::string(interface.qualified_name);
        quote! { (#identity, #name) }
    });
    Ok(quote! {
        /// Names and exact callable contracts reached from this module's IDL declarations.
        /// Look up unused reexports in their defining modules.
        pub static #member: #nc::idl_metadata::MetadataNames = #nc::idl_metadata::MetadataNames {
            values: &[#(#values),*],
            interfaces: &[#(#interfaces),*],
        };
    })
}

/// Records a callable leaf without following the interface's methods.
fn record_interface<'a>(names: &mut Option<&mut InterfaceNames<'a>>, interface: InterfaceName<'a>) -> Result<(), GenerateError> {
    if let Some(names) = names.as_deref_mut() {
        if names
            .insert(interface.iid.to_uuid_bytes(), interface)
            .is_some_and(|previous| previous != interface)
        {
            return Err(GenerateError::new(format!(
                "conflicting interface names or signatures for {} ({})",
                interface.qualified_name, interface.iid
            )));
        }
    }
    Ok(())
}

/// Walks a bounded set of bound declarations without native recursion.
///
/// The module catalog collects callable leaves and all named arguments. The
/// rooted value view keeps its existing field closure and projection order.
fn walk<'a>(
    graph: &Generation<'a>,
    preferred: &'a ResolvedModule,
    mut work: Vec<Work<'a>>,
    mut interfaces: Option<&mut InterfaceNames<'a>>,
) -> Result<BTreeMap<&'a str, ResolvedDeclaration<'a>>, GenerateError> {
    let mut visited = BTreeSet::new();
    let mut values = BTreeMap::<&str, ResolvedDeclaration<'_>>::new();
    while let Some(next) = work.pop() {
        match next {
            Work::Base { module, name } => work.push(Work::Declaration(resolve(graph, module, name)?)),
            Work::Declaration(value) => {
                if let DeclarationKind::Interface(interface) = &value.declaration.kind {
                    if !visited.insert(value.module.source.name.qualify(&value.declaration.name)) {
                        continue;
                    }
                    record_interface(&mut interfaces, value.identity.into())?;
                    // Process arguments, local methods, then bases in authored order.
                    for name in interface.bases.iter().rev() {
                        work.push(Work::Base { module: value.module, name });
                    }
                    for method in interface.methods.iter().rev() {
                        work.push(Work::Type { module: value.module, ty: &method.output });
                        for parameter in method.parameters.iter().rev() {
                            work.push(Work::Type { module: value.module, ty: &parameter.ty });
                        }
                    }
                } else {
                    let value = graph.graph.local_projection(preferred, &value.identity.qualified_name).unwrap_or(value);
                    let name = value.identity.qualified_name.as_str();
                    if let Some(previous) = values.get(name) {
                        if previous.identity.id != value.identity.id || previous.identity.abi_signature != value.identity.abi_signature {
                            return Err(GenerateError::new(format!("conflicting value metadata for {name}")));
                        }
                        continue;
                    }
                    values.insert(name, value);
                    for ty in crate::resolve::value_fields(value.declaration).into_iter().rev() {
                        work.push(Work::Type { module: value.module, ty });
                    }
                    if interfaces.is_some() {
                        push_arguments(&mut work, value);
                    }
                    continue;
                }
                push_arguments(&mut work, value);
            }
            Work::Type { module, mut ty } => loop {
                match ty {
                    IdlType::Named(name) if !name.is_str() => {
                        if let Some(intrinsic) = interface_metadata::intrinsic(name) {
                            record_interface(&mut interfaces, intrinsic)?;
                            break;
                        }
                        let value = resolve(graph, module, name)?;
                        if matches!(value.declaration.kind, DeclarationKind::Interface(_)) {
                            record_interface(&mut interfaces, value.identity.into())?;
                        } else {
                            work.push(Work::Declaration(value));
                        }
                        break;
                    }
                    IdlType::ComArc(value)
                    | IdlType::ComWeak(value)
                    | IdlType::ComBox(value)
                    | IdlType::Borrowed(value)
                    | IdlType::BorrowedMut(value)
                    | IdlType::Vector(value)
                    | IdlType::UnsizedSlice(value)
                    | IdlType::Slice(value)
                    | IdlType::OutputSlice(value)
                    | IdlType::Array { element: value, .. } => ty = value,
                    _ => break,
                }
            },
        }
    }
    Ok(values)
}

/// Visits specialization arguments in the same scope that produced the instance.
fn push_arguments<'a>(work: &mut Vec<Work<'a>>, value: ResolvedDeclaration<'a>) {
    if let Some(specialization) = &value.declaration.specialization {
        for ty in specialization.arguments.iter().rev() {
            work.push(Work::Type { module: value.module, ty });
        }
    }
}
