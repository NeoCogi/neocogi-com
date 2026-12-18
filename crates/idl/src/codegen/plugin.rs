//! Parsing and expansion of plugin descriptors.
//!
//! A typed Rust acquisition return supplies the exact signed interface and
//! associated handle mode. The macro emits immutable metadata, a native
//! result adapter and the optional DLL discovery export.

use std::collections::HashSet;

use neocogi_com::NC_COM_MAX_PLUGIN_DEPENDENCIES;
use quote::{ToTokens, quote};
use syn::parse::{Parse, ParseStream};
use syn::ext::IdentExt;
use syn::spanned::Spanned;
use syn::{GenericArgument, Ident, ItemFn, LitStr, Path, PathArguments, Result, ReturnType, Token, Type, bracketed, parenthesized};

use crate::codegen::args::{PluginGuid, parse_guid_arg};
use crate::codegen::util::{PrivateNames, sdk_crate_path, stable_guid, validate_version_literal};

/// Module-level accessor owned by this procedure; source admission uses Rust identity.
const ACCESSOR_NAME: &str = "plugin_descriptor";

/// Normalized inputs to one `plugin!` declaration.
pub struct PluginArgs {
    /// Optional checked plugin ID; omission derives it from `name`.
    plugin_id: Option<PluginGuid>,
    /// Normative dotted plugin name.
    name: LitStr,
    /// Static plugin release version.
    version: Option<LitStr>,
    /// Hard plugin dependencies that must already be registered.
    dependencies: Vec<Path>,
    /// Optional path overriding automatic `neocogi-com-sdk` discovery.
    runtime_crate: Option<Path>,
}

impl Parse for PluginArgs {
    /// Parses named fields and rejects ambiguous or repeated declarations.
    fn parse(input: ParseStream<'_>) -> Result<Self> {
        let mut plugin_id = None;
        let mut name = None;
        let mut version = None;
        let mut dependencies = None;
        let mut runtime_crate = None;

        while !input.is_empty() {
            let keyword: Ident = input.parse()?;
            if keyword == "plugin_id" {
                if plugin_id.is_some() {
                    return Err(syn::Error::new(keyword.span(), "duplicate plugin_id(...)"));
                }
                let content;
                parenthesized!(content in input);
                plugin_id = Some(parse_guid_arg(&content, "plugin_id")?);
            } else if keyword == "name" {
                parse_unique_value(input, keyword, &mut name, "name")?;
            } else if keyword == "version" {
                parse_unique_value(input, keyword, &mut version, "version")?;
            } else if keyword == "dependencies" {
                if dependencies.is_some() {
                    return Err(syn::Error::new(keyword.span(), "duplicate dependencies = [...]"));
                }
                input.parse::<Token![=]>()?;
                dependencies = Some(parse_path_list(input)?);
            } else if keyword == "neocogi_com" {
                parse_unique_value(input, keyword, &mut runtime_crate, "neocogi_com")?;
            } else {
                return Err(syn::Error::new(
                    keyword.span(),
                    "expected plugin_id(...), name = ..., version = ..., dependencies = [...], or neocogi_com = path",
                ));
            }

            if input.is_empty() {
                break;
            }
            input.parse::<Token![,]>()?;
        }

        let dependencies = dependencies.unwrap_or_default();
        reject_duplicate_paths(&dependencies, "plugin dependency")?;

        Ok(Self {
            plugin_id,
            name: name.ok_or_else(|| syn::Error::new(input.span(), "expected name = ..."))?,
            version,
            dependencies,
            runtime_crate,
        })
    }
}

/// Parses one `keyword = value` field exactly once.
fn parse_unique_value<T: Parse>(input: ParseStream<'_>, keyword: Ident, slot: &mut Option<T>, name: &str) -> Result<()> {
    if slot.is_some() {
        return Err(syn::Error::new(keyword.span(), format!("duplicate {name} = ...")));
    }
    input.parse::<Token![=]>()?;
    *slot = Some(input.parse()?);
    Ok(())
}

/// Parses one bracketed list of ordinary Rust module paths.
fn parse_path_list(input: ParseStream<'_>) -> Result<Vec<Path>> {
    let content;
    bracketed!(content in input);
    let paths = content.parse_terminated(Path::parse_mod_style, Token![,])?;
    if let Some(extra) = paths.iter().nth(NC_COM_MAX_PLUGIN_DEPENDENCIES) {
        return Err(syn::Error::new(
            extra.span(),
            format!("at most {NC_COM_MAX_PLUGIN_DEPENDENCIES} plugin dependencies are allowed"),
        ));
    }
    Ok(paths.into_iter().collect())
}

/// Rejects duplicate path spellings before they become ambiguous static rows.
fn reject_duplicate_paths(paths: &[Path], subject: &str) -> Result<()> {
    let mut seen = HashSet::with_capacity(paths.len());
    for path in paths {
        if !seen.insert(path.to_token_stream().to_string()) {
            return Err(syn::Error::new(path.span(), format!("duplicate {subject} path")));
        }
    }
    Ok(())
}

/// Emits immutable plugin metadata backed by one exact typed factory interface.
pub fn expand_plugin(args: PluginArgs, input: ItemFn) -> Result<proc_macro2::TokenStream> {
    let nc = sdk_crate_path(args.runtime_crate.as_ref());
    let signature = &input.sig;
    if signature.ident.unraw() == ACCESSOR_NAME {
        return Err(syn::Error::new(
            signature.ident.span(),
            "plugin acquisition conflicts with generated plugin_descriptor accessor",
        ));
    }
    let accessor = Ident::new(ACCESSOR_NAME, signature.ident.span());
    if signature.inputs.len() != 1
        || !signature.generics.params.is_empty()
        || signature.generics.where_clause.is_some()
        || signature.asyncness.is_some()
        || signature.unsafety.is_some()
        || signature.abi.is_some()
        || signature.variadic.is_some()
        || signature.constness.is_some()
    {
        return Err(syn::Error::new_spanned(
            signature,
            "plugin acquisition must be a safe, non-generic Rust function taking one RuntimeHandle argument",
        ));
    }
    let ReturnType::Type(_, output) = &signature.output else {
        return Err(syn::Error::new_spanned(
            signature,
            "plugin acquisition must return Result<ComArc<RootAbi>, NcStatus>",
        ));
    };
    let owned = first_type_argument(output, "Result")?;
    let interface = first_type_argument(owned, "ComArc")?;
    if let Some(version) = &args.version {
        validate_version_literal(version)?;
    }
    let identity = args.plugin_id.unwrap_or_else(|| PluginGuid::AutoGuid { value: args.name.clone() });
    let plugin_id = stable_guid(identity, &args.name, &nc)?;
    let dependency_len = args.dependencies.len();
    let dependency_count = dependency_len as u32;
    let dependencies = args.dependencies.iter().map(|dependency| {
        quote! {
            #nc::NcPluginDependencyDescriptor {
                plugin_id: #dependency,
            }
        }
    });
    let acquire = &signature.ident;
    // The loader and generated implementation use the same fixed descriptor getter symbol.
    let export = Ident::new(neocogi_com::NC_GET_PLUGIN_DESCRIPTOR_SYMBOL, acquire.span());
    let name = &args.name;
    let version = args
        .version
        .as_ref()
        // This reference is expanded in the implementation's macro namespace. A local
        // env! must not replace the compiler's package-version lookup.
        .map_or_else(|| quote! { ::core::env!("CARGO_PKG_VERSION") }, |version| quote! { #version });

    // Seed every authored reference before adding private function-scoped items.
    // The GUID expression can itself contain a caller-provided constant path.
    let paths = &args.dependencies;
    let mut names = PrivateNames::new(quote! { #input #nc #interface #plugin_id #version #(#paths)* });
    let version_name = names.fresh("NC_COM_PLUGIN_VERSION");
    let dependencies_name = names.fresh("NC_COM_PLUGIN_DEPENDENCIES");
    let descriptor_name = names.fresh("NC_COM_PLUGIN_DESCRIPTOR");
    let adapter = names.fresh("__nc_acquire_plugin_root");
    let output = names.binding("__nc_output");
    let host = names.binding("__nc_host_api");

    let binding_imports = names.binding_imports();
    Ok(quote! {
        #input

        /// Returns immutable assembly metadata without constructing a root.
        /// Private items have function scope; their names are fresh against every
        /// authored acquisition/dependency reference, including printed source.
        pub const fn #accessor() -> &'static #nc::NcPluginDescriptor {
        #binding_imports
        const #version_name: &::core::primitive::str = #version;
        const _: () = ::core::assert!(#nc::validate_version_text(#version_name).is_ok(), "invalid plugin descriptor version");

        /// Hard plugin dependencies required before this interface can be acquired.
        static #dependencies_name: [#nc::NcPluginDependencyDescriptor; #dependency_len] = [
            #(#dependencies,)*
        ];

        const _: () = #nc::__nc_check_plugin_contract(#plugin_id, <#interface as #nc::ComInterface>::INTERFACE_ID, &#dependencies_name);

        /// Immutable plugin metadata consumed by the host runtime.
        static #descriptor_name: #nc::NcPluginDescriptor = #nc::NcPluginDescriptor {
            abi_magic: #nc::NC_COM_ABI_MAGIC,
            abi_version: #nc::NC_COM_ABI_VERSION,
            plugin_id: #plugin_id,
            qualified_name: #nc::NcStaticUtf8::from_static(#name),
            plugin_version: #nc::NcStaticUtf8::from_static(#version_name),
            dependency_count: #dependency_count,
            dependencies: #dependencies_name.as_ptr(),
            root_factory: <#interface as #nc::ComInterface>::INTERFACE_ID,
            acquire: ::core::option::Option::Some(#adapter),
        };

        /// Runs the implementation on the issuer's validated host and transfers its exact root.
        ///
        /// # Safety
        /// The caller supplies a complete, validated process-lived host graph with
        /// concurrently callable functions and keeps its tables and code live.
        unsafe extern "C" fn #adapter(#host: *const #nc::NcHostApi) -> #nc::NcFactoryResult {
            let #host = unsafe { #nc::RuntimeHandle::__from_validated_host_api(#host) };
            #nc::NcFactoryResult::__nc_from_result::<#interface>(#acquire(#host))
        }

        &#descriptor_name
        }

        // The gate belongs to the implementation crate. Static-only local uses need
        // not declare the feature; suppress the intentional gate only here.
        #[allow(unexpected_cfgs)]
        const _: () = {
        #binding_imports
        /// Provides immutable metadata while this dynamic plugin remains mapped.
        ///
        /// # Safety
        /// `out` must be null or writable for one descriptor pointer. The caller
        /// must retain the library while using any reachable metadata or code.
        #[cfg(feature = "dynamic-plugin")]
        #[unsafe(no_mangle)]
        pub unsafe extern "C" fn #export(#output: *mut *const #nc::NcPluginDescriptor) -> #nc::NcStatus {
            if #output.is_null() {
                return #nc::NC_E_POINTER;
            }
            // SAFETY: The caller supplied one writable slot. This immutable
            // descriptor and its resolved dependencies were checked at compile time.
            unsafe { #output.write(#accessor()) };
            #nc::NC_OK
        }
        };
    })
}

/// Requires explicit Result/ComArc syntax so metadata is derived from the typed return.
/// Rust checks the complete function signature, status type and threading afterward.
fn first_type_argument<'a>(ty: &'a Type, expected: &str) -> Result<&'a Type> {
    if let Type::Path(path) = ty {
        if let Some(segment) = path.path.segments.last() {
            if segment.ident == expected {
                if let PathArguments::AngleBracketed(arguments) = &segment.arguments {
                    if let Some(GenericArgument::Type(argument)) = arguments.args.first() {
                        return Ok(argument);
                    }
                }
            }
        }
    }
    Err(syn::Error::new_spanned(
        ty,
        format!("plugin acquisition requires an explicit {expected}<...> return type"),
    ))
}

#[cfg(test)]
mod tests {
    use super::{NC_COM_MAX_PLUGIN_DEPENDENCIES, PluginArgs};

    /// Repeated plugin dependencies cannot produce ambiguous registration rows.
    #[test]
    fn duplicate_dependencies_are_rejected() {
        let error = syn::parse_str::<PluginArgs>(
            r#"name = "nc.tests.plugin", version = "1.0.0",
                dependencies = [implementation::ID, implementation::ID],"#,
        )
        .err()
        .expect("duplicate dependency must fail");
        assert_eq!(error.to_string(), "duplicate plugin dependency path");
    }

    /// The authoring limit admits a full descriptor and points at the first excess dependency.
    #[test]
    fn plugin_dependency_count_is_bounded_before_emission() {
        let args = |count| {
            let paths = (0..count).map(|index| format!("DEPENDENCY_{index}")).collect::<Vec<_>>().join(", ");
            syn::parse_str::<PluginArgs>(&format!(r#"name = "nc.tests.plugin", dependencies = [{paths}]"#))
        };
        assert_eq!(args(NC_COM_MAX_PLUGIN_DEPENDENCIES).unwrap().dependencies.len(), NC_COM_MAX_PLUGIN_DEPENDENCIES);
        let error = args(NC_COM_MAX_PLUGIN_DEPENDENCIES + 1).err().expect("excess dependency must fail");
        assert_eq!(
            error.to_string(),
            format!("at most {NC_COM_MAX_PLUGIN_DEPENDENCIES} plugin dependencies are allowed")
        );
    }
}

/// Admission checks run before emitting descriptor or ABI adapter code.
#[cfg(test)]
mod signature_tests {
    /// Every unsupported signature is rejected at its authored function.
    #[test]
    fn rejects_non_bootstrap_function_shapes() {
        for source in [
            "fn root() -> Result<ComArc<I>, NcStatus> { todo!() }",
            "unsafe fn root(runtime: RuntimeHandle) -> Result<ComArc<I>, NcStatus> { todo!() }",
            "async fn root(runtime: RuntimeHandle) -> Result<ComArc<I>, NcStatus> { todo!() }",
            "extern \"C\" fn root(runtime: RuntimeHandle) -> Result<ComArc<I>, NcStatus> { todo!() }",
            "fn root<T>(runtime: RuntimeHandle) -> Result<ComArc<I>, NcStatus> { todo!() }",
            "fn root(runtime: RuntimeHandle) -> Result<ComBox<I>, NcStatus> { todo!() }",
            "fn root(runtime: RuntimeHandle) -> AliasedResult { todo!() }",
            "fn root(runtime: RuntimeHandle) {}",
            "fn root(a: RuntimeHandle, b: RuntimeHandle) -> Result<ComArc<I>, NcStatus> { todo!() }",
            "fn root(runtime: RuntimeHandle) -> Result<ComArc<I>, NcStatus> where RuntimeHandle: Copy { todo!() }",
        ] {
            let args = syn::parse_str("name = \"nc.test.invalid\"").unwrap();
            let function = syn::parse_str(source).unwrap();
            assert!(super::expand_plugin(args, function).is_err(), "{source}");
        }
    }
}
