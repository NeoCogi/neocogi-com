//! Shared name, identity, and diagnostic helpers for macro expansion.
//!
//! These utilities select the canonical or explicitly supplied runtime path,
//! validate stable GUID and version literals, enforce ABI count widths, derive
//! collision-resistant generated identifiers, and combine independent `syn`
//! errors so callers see all actionable problems from one expansion.

use std::collections::HashSet;
use quote::{ToTokens, format_ident, quote};
use syn::{Generics, Ident, LitStr, Path, Result};

use crate::Threading;
use crate::codegen::args::PluginGuid;

/// Spells the signed capability in native interface and passing descriptors.
pub(crate) fn threading_descriptor(threading: Threading, nc: &Path) -> proc_macro2::TokenStream {
    match threading {
        Threading::Local => quote! { #nc::NcAbiThreadingMode::LocalOnly },
        Threading::Shared => quote! { #nc::NcAbiThreadingMode::Shared },
        Threading::Send => quote! { #nc::NcAbiThreadingMode::SendOnly },
        Threading::Sync => quote! { #nc::NcAbiThreadingMode::SyncOnly },
    }
}

/// Resolves both independent Rust auto-trait requirements from the signed declaration.
pub(crate) fn threading_traits(threading: Threading) -> [(Ident, bool); 2] {
    [
        (format_ident!("Send"), threading.supports(Threading::Send)),
        (format_ident!("Sync"), threading.supports(Threading::Sync)),
    ]
}

/// Checks the actual imported marker's Rust traits in addition to its ABI constant.
pub(crate) fn assert_threading_traits(ty: &Path, threading: Threading) -> proc_macro2::TokenStream {
    let mut names = PrivateNames::new(ty);
    let assertions = threading_traits(threading).into_iter().map(|(auto_trait, required)| {
        if required {
            let require = names.fresh(&format!("__nc_idl_requires_{}", auto_trait.to_string().to_ascii_lowercase()));
            quote! {
                const fn #require<T: ?::core::marker::Sized + ::core::marker::#auto_trait>() {}
                #require::<#ty>();
            }
        } else {
            let reject = names.fresh(&format!("__NcIdlRejects{auto_trait}"));
            let present = names.fresh(&format!("__NcIdlHas{auto_trait}"));
            // A marker with the forbidden trait has two choices for A. Only
            // the unconditional implementation may match unambiguously.
            quote! {
                struct #present;
                trait #reject<A> { const CHECK: (); }
                impl<T: ?::core::marker::Sized> #reject<()> for T { const CHECK: () = (); }
                impl<T: ?::core::marker::Sized + ::core::marker::#auto_trait> #reject<#present> for T { const CHECK: () = (); }
                let () = <#ty as #reject<_>>::CHECK;
            }
        }
    });
    quote! { #(#assertions)* }
}

/// Creates a private local binding with macro-definition hygiene.
///
/// Authored members and types keep their original tokens. Callers must also use
/// separate positional bindings rather than source names: checked-in generated
/// Rust is printed and reparsed, which cannot retain a token's syntax context.
pub(crate) fn private_ident(name: &str) -> Ident {
    Ident::new(name, proc_macro2::Span::mixed_site())
}

/// Private names for one generated lexical scope, disjoint from authored syntax.
///
/// A fixed prefix or mixed-site span does not protect a type parameter after
/// printing. Collect every identifier that will enter the scope, including path
/// segments and raw identifiers, before allocating implementation-owned names.
/// Private item definitions must additionally live in an anonymous scope: this
/// allocator cannot inspect unrelated items surrounding a macro invocation.
pub(crate) struct PrivateNames {
    /// Authored and already allocated identifiers, normalized without `r#`.
    occupied: HashSet<String>,
    /// Executable binding names that need protection from ambient const patterns.
    bindings: Vec<Ident>,
}

impl PrivateNames {
    /// Seeds one scope from its complete authored input and configured paths.
    pub(crate) fn new(authored: impl ToTokens) -> Self {
        let mut occupied = HashSet::new();
        Self::collect_identifiers(authored.into_token_stream(), &mut occupied);
        Self { occupied, bindings: Vec::new() }
    }

    /// Recurses through syntax groups without interpreting literal contents.
    fn collect_identifiers(tokens: proc_macro2::TokenStream, names: &mut HashSet<String>) {
        for token in tokens {
            match token {
                proc_macro2::TokenTree::Ident(ident) => {
                    names.insert(ident.to_string().trim_start_matches("r#").to_owned());
                }
                proc_macro2::TokenTree::Group(group) => Self::collect_identifiers(group.stream(), names),
                _ => {}
            }
        }
    }

    /// Allocates a deterministic spelling absent from this scope's authored syntax.
    pub(crate) fn fresh(&mut self, stem: &str) -> Ident {
        self.fresh_family(stem, &[""])
    }

    /// Reserves an argument and every derived buffer helper as one family.
    /// Checking only the base would let an authored const expression capture a
    /// later `_values` or `_written` binding after printing. The
    /// suffix inventory includes the empty suffix for the base binding itself.
    pub(crate) fn fresh_family(&mut self, stem: &str, suffixes: &[&str]) -> Ident {
        let mut candidate = stem.to_owned();
        let mut ordinal = 0usize;
        while suffixes.iter().any(|suffix| self.occupied.contains(&format!("{candidate}{suffix}"))) {
            candidate = format!("{stem}_{ordinal}");
            ordinal += 1;
        }
        for suffix in suffixes {
            self.occupied.insert(format!("{candidate}{suffix}"));
        }
        private_ident(&candidate)
    }

    /// Allocates a local/parameter binding, also protecting its Rust pattern lookup.
    pub(crate) fn binding(&mut self, stem: &str) -> Ident {
        self.binding_family(stem, &[""])
    }

    /// Allocates one argument plus its buffer bindings.
    pub(crate) fn binding_family(&mut self, stem: &str, suffixes: &[&str]) -> Ident {
        let base = self.fresh_family(stem, suffixes);
        self.bindings.extend(suffixes.iter().map(|suffix| private_ident(&format!("{base}{suffix}"))));
        base
    }

    /// Owns binding lookup inside an anonymous implementation scope.
    ///
    /// Rust treats an identifier pattern as an ambient constant/variant when one
    /// exists, even for mixed-site tokens. A private function import permits local
    /// bindings to shadow that name. Freshness keeps these aliases away from every
    /// authored reference; lexical scope keeps them out of the application module.
    /// No imported function is called or instantiated and no runtime state exists.
    pub(crate) fn binding_imports(&self) -> proc_macro2::TokenStream {
        Self::emit_binding_imports(self.bindings.iter())
    }

    /// Protects registered names that occur in one finished anonymous scope.
    /// Scan the items before inserting imports so a reservation alone cannot
    /// count as a use. Preserve allocation order and the original identifier spans.
    pub(crate) fn binding_imports_for(&self, items: &proc_macro2::TokenStream) -> proc_macro2::TokenStream {
        let mut used = HashSet::new();
        Self::collect_identifiers(items.clone(), &mut used);
        let mut bindings = self.bindings.iter().filter(|name| used.contains(&name.to_string())).peekable();
        if bindings.peek().is_none() {
            return proc_macro2::TokenStream::new();
        }
        Self::emit_binding_imports(bindings)
    }

    /// Spells the private aliases that keep generated patterns local.
    fn emit_binding_imports<'a>(bindings: impl Iterator<Item = &'a Ident>) -> proc_macro2::TokenStream {
        quote! {
            #[allow(unused_imports)]
            use ::core::convert::{ #(identity as #bindings),* };
        }
    }
}

/// Derives a public companion with authored navigation and the shared API policy.
pub(crate) fn interface_companion_ident(name: &Ident, companion: neocogi_com::NcComInterfaceCompanion) -> Ident {
    format_ident!("{name}{}", companion.suffix(), span = name.span())
}

/// Selects the named SDK dependency used by ordinary IDL and macro output.
pub(crate) fn sdk_crate_path(override_path: Option<&Path>) -> Path {
    override_path.cloned().unwrap_or_else(|| syn::parse_quote!(::neocogi_com_sdk))
}

/// Validates a qualified name and emits its matching explicit, derived, or path GUID.
pub(crate) fn stable_guid(attr: PluginGuid, qualified_name: &syn::LitStr, nc: &Path) -> Result<proc_macro2::TokenStream> {
    let name = qualified_name.value();
    neocogi_com::validate_qualified_name(&name)
        .map_err(|error| syn::Error::new(qualified_name.span(), format!("invalid descriptor qualified name: {error}")))?;
    let expected = neocogi_com::guid_from_qualified_name(&name);
    match attr {
        PluginGuid::Explicit(value) => {
            let actual = value.value().parse::<neocogi_com::NcGuid>().map_err(|err| syn::Error::new(value.span(), err))?;
            if actual != expected {
                return Err(syn::Error::new(
                    value.span(),
                    format!("explicit UUID does not match qualified name `{name}`; expected {expected}"),
                ));
            }
            guid_tokens(actual, nc)
        }
        PluginGuid::AutoGuid { value } => {
            if value.value() != name {
                return Err(syn::Error::new(value.span(), "auto_guid must exactly match the descriptor qualified name"));
            }
            Ok(quote! { #nc::guid_from_qualified_name(#qualified_name) })
        }
        PluginGuid::Path(path) => {
            let mut names = PrivateNames::new(quote! { #path #nc });
            let provided = names.fresh("__NC_PROVIDED_GUID");
            let derived = names.fresh("__NC_DERIVED_GUID");
            Ok(quote! {{
                const #provided: #nc::NcGuid = #path;
                const #derived: #nc::NcGuid = #nc::guid_from_qualified_name(#qualified_name);
                const _: () = ::core::assert!(
                    #provided.data1 == #derived.data1
                        && #provided.data2 == #derived.data2
                        && #provided.data3 == #derived.data3
                        && #provided.data4[0] == #derived.data4[0]
                        && #provided.data4[1] == #derived.data4[1]
                        && #provided.data4[2] == #derived.data4[2]
                        && #provided.data4[3] == #derived.data4[3]
                        && #provided.data4[4] == #derived.data4[4]
                        && #provided.data4[5] == #derived.data4[5]
                        && #provided.data4[6] == #derived.data4[6]
                        && #provided.data4[7] == #derived.data4[7],
                    "GUID constant does not match the descriptor qualified name",
                );
                #provided
            }})
        }
    }
}

/// Applies core descriptor version policy at the literal's source span.
pub(crate) fn validate_version_literal(version: &LitStr) -> Result<()> {
    neocogi_com::validate_version_text(&version.value()).map_err(|error| syn::Error::new(version.span(), format!("invalid descriptor version: {error}")))
}

/// Converts a generated table length to the ABI's `u32` count domain.
pub(crate) fn checked_u32_len(len: usize, span: proc_macro2::Span, description: &str) -> Result<u32> {
    u32::try_from(len).map_err(|_| syn::Error::new(span, format!("{description} exceeds the ABI limit of {}", u32::MAX)))
}

/// Emits a field-wise GUID literal independent of host memory byte order.
pub(crate) fn guid_tokens(value: neocogi_com::NcGuid, nc: &Path) -> Result<proc_macro2::TokenStream> {
    let (data1, data2, data3, data4) = value.fields();
    let bytes = data4.iter().map(|byte| quote! { #byte });
    Ok(quote! {
        #nc::NcGuid {
            data1: #data1,
            data2: #data2,
            data3: #data3,
            data4: [#(#bytes),*],
        }
    })
}

/// Inserts or combines one error into an optional aggregate diagnostic.
pub(crate) fn push_error(errors: &mut Option<syn::Error>, err: syn::Error) {
    if let Some(errors) = errors {
        errors.combine(err);
    } else {
        *errors = Some(err);
    }
}

/// Rejects generic parameters and where clauses for fixed ABI declarations.
pub(crate) fn validate_no_generics(generics: &Generics, subject: &str) -> Result<()> {
    let mut errors = None;

    if !generics.params.is_empty() {
        push_error(&mut errors, syn::Error::new_spanned(generics, format!("{subject} cannot be generic")));
    }
    if let Some(where_clause) = &generics.where_clause {
        push_error(
            &mut errors,
            syn::Error::new_spanned(where_clause, format!("{subject} cannot have where clauses")),
        );
    }

    if let Some(errors) = errors { Err(errors) } else { Ok(()) }
}

/// Clones a path and replaces its final identifier while retaining qualification.
pub(crate) fn path_with_last_ident(path: &Path, ident: Ident) -> Path {
    let mut path = path.clone();
    let last = path.segments.last_mut().expect("object interface path has at least one segment");
    last.ident = ident;
    path
}

#[cfg(test)]
mod tests {
    use super::{PrivateNames, checked_u32_len};
    use quote::quote;

    /// Reserved families remain intact while each block imports only its tokens.
    #[test]
    fn binding_imports_use_each_scopes_identifiers() {
        let mut names = PrivateNames::new(quote! {});
        let argument = names.binding_family("__nc_arg_0", &["", "_offset", "_written"]);
        let status = names.binding("__nc_status");
        let caller = quote! {
            let #status = (|| { let r#__nc_arg_0_offset = #argument; r#__nc_arg_0_offset })();
            "__nc_arg_0_written";
        };
        let implementation = quote! { { let __nc_arg_0_written = 0; __nc_arg_0_written } };
        let caller_imports = quote! {
            #[allow(unused_imports)]
            use ::core::convert::{identity as __nc_arg_0, identity as __nc_arg_0_offset, identity as __nc_status};
        };
        let implementation_imports = quote! {
            #[allow(unused_imports)]
            use ::core::convert::{identity as __nc_arg_0_written};
        };
        assert_eq!(names.binding_imports_for(&caller).to_string(), caller_imports.to_string());
        assert_eq!(names.binding_imports_for(&implementation).to_string(), implementation_imports.to_string());
        assert!(names.binding_imports_for(&quote! { "__nc_arg_0"; __nc_arg_0_written_extra; }).is_empty());
    }

    #[test]
    fn u32_lengths_are_checked_before_codegen() {
        assert_eq!(checked_u32_len(u32::MAX as usize, proc_macro2::Span::call_site(), "test").unwrap(), u32::MAX);

        #[cfg(target_pointer_width = "64")]
        assert_eq!(
            checked_u32_len(u32::MAX as usize + 1, proc_macro2::Span::call_site(), "test count",)
                .unwrap_err()
                .to_string(),
            "test count exceeds the ABI limit of 4294967295"
        );
    }
}
