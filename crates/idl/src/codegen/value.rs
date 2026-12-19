//! One recursive converter for compiler-selected copied and owned IDL values.
//!
//! Application fields never double as unchecked foreign wire fields. This module
//! emits raw C records, a tag-selected union for enums, and concrete backing
//! guards. Field traversal always delegates to the same ComValue contract.

use proc_macro2::TokenStream;
use quote::{format_ident, quote};
use syn::{Fields, Ident, Visibility};

use crate::codegen::util::PrivateNames;

/// A record or enum alternative with its declared tag and ordered field shape.
pub(crate) struct ValueCase {
    /// None identifies a record; Some names an enum alternative.
    pub(crate) variant: Option<Ident>,
    /// Raw discriminant used only by tagged enums.
    pub(crate) tag: TokenStream,
    /// Already-bound IDL field types; native Self, type macros and ambient aliases are not inputs.
    pub(crate) fields: Fields,
}

/// Generates a complete checked codec without altering the application type.
/// Field types already name their compiler-selected owner and are used directly.
/// Wire/storage/layout/cost emission must not resolve native Rust syntax again.
pub(crate) fn expand(
    name: &Ident,
    visibility: &Visibility,
    cases: &[ValueCase],
    signature: TokenStream,
    inline: bool,
    copied_tag: Option<&Ident>,
    nc: &syn::Path,
) -> TokenStream {
    let authored_fields = cases.iter().map(|case| &case.fields);
    let authored_variants = cases.iter().filter_map(|case| case.variant.as_ref());
    let mut names = PrivateNames::new(quote! { #name #nc #(#authored_fields)* #(#authored_variants)* });
    let wire_name = names.fresh("__NcAbiRepr");
    let union_name = names.fresh("__NcPayload");
    let storage_name = names.fresh("__NcKeepAlive");
    // These are implementation locals, never authored field bindings. Positional
    // renaming remains correct when generated tokens are serialized as Rust text.
    let budget = names.binding("__nc_budget");
    let wire_input = names.binding("__nc_wire");
    let raw_record = names.binding("__nc_raw_record");
    let cost = names.binding("__nc_cost");
    let is_enum = cases.first().is_some_and(|case| case.variant.is_some());
    debug_assert_eq!(copied_tag.is_some(), inline && is_enum);
    let valid = inline.then(|| names.binding("__nc_layout_valid"));
    let mut case_layouts = Vec::new();
    let mut wires = Vec::new();
    let mut members = Vec::new();
    let mut storages = Vec::new();
    let mut encode = Vec::new();
    let mut decode = Vec::new();
    let mut encode_prechecked = Vec::new();
    let mut decode_prechecked = Vec::new();
    let mut validate_prechecked = Vec::new();
    let mut fixed_costs = Vec::new();
    for (index, case) in cases.iter().enumerate() {
        let case_cost = names.fresh("__NC_CASE_COST");
        let case_wire = if is_enum {
            names.fresh(&format!("__NcCase{index}"))
        } else {
            wire_name.clone()
        };
        let case_storage = format_ident!("Case{index}");
        let member = format_ident!("case_{index}");
        let mut raw_fields = Vec::new();
        let mut stored_fields = Vec::new();
        let mut bindings = Vec::new();
        let mut field_members = Vec::new();
        let mut encoding = Vec::new();
        let mut decoding = Vec::new();
        let mut encoding_fixed = Vec::new();
        let mut decoding_fixed = Vec::new();
        let mut raw_values = Vec::new();
        let mut stored_values = Vec::new();
        for (position, field) in case.fields.iter().enumerate() {
            // Preserve the public member, but never introduce it as a local.
            // Prefixes alone cannot prevent an author from choosing the same name.
            let member = field.ident.clone().unwrap_or_else(|| format_ident!("field_{position}"));
            let binding = names.binding(&format!("__nc_field_{position}"));
            let raw = names.binding(&format!("__nc_wire_field_{position}"));
            let stored = names.binding(&format!("__nc_storage_field_{position}"));
            let ty = &field.ty;
            raw_fields.push(quote! { /// Recursively checked raw field; never an application reference.
            pub #member: <#ty as #nc::ComValue>::AbiRepr });
            stored_fields.push(quote! { /// Retains this field's converted indirect storage through the call.
            #member: <#ty as #nc::ComValue>::KeepAlive });
            // A local copy allows packed application fields to be borrowed safely.
            let field_value = if inline {
                quote! { &#binding }
            } else {
                quote! { #binding }
            };
            encoding.push(quote! {
                let (#raw, #stored) = match <#ty as #nc::ComValue>::FIXED_COST {
                    // SAFETY: this alternative's aggregate preflight includes every fixed child.
                    ::core::option::Option::Some(_) => unsafe { <#ty as #nc::ComValue>::encode_prechecked(#field_value) },
                    ::core::option::Option::None => <#ty as #nc::ComValue>::encode_value(#field_value, #budget),
                }?;
            });
            decoding.push(quote! {
                match <#ty as #nc::ComValue>::FIXED_COST {
                    // SAFETY: the selected raw field is live and its cost was included
                    // in the enclosing preflight. Content validation still happens here.
                    ::core::option::Option::Some(_) => unsafe { <#ty as #nc::ComValue>::decode_prechecked(&#raw_record.#member) },
                    // SAFETY: this field's active backing remains live for conversion.
                    ::core::option::Option::None => unsafe { <#ty as #nc::ComValue>::decode_value(&#raw_record.#member, #budget) },
                }?
            });
            encoding_fixed.push(quote! {
                // SAFETY: the enclosing proof includes this active child.
                let (#raw, #stored) = unsafe { <#ty as #nc::ComValue>::encode_prechecked(#field_value) }?;
            });
            decoding_fixed.push(quote! {
                // SAFETY: the selected field is initialized, it supports prechecked decoding,
                // and this converter still validates every restricted raw value.
                unsafe { <#ty as #nc::ComValue>::decode_prechecked(&#raw_record.#member) }?
            });
            raw_values.push(quote! { #member: #raw });
            stored_values.push(quote! { #member: #stored });
            field_members.push(member);
            bindings.push(binding);
        }
        let constructor = match &case.variant {
            Some(variant) => quote! { Self::#variant },
            None => quote! { Self },
        };
        let (pattern, decoded) = match &case.fields {
            Fields::Unit => (constructor.clone(), constructor.clone()),
            Fields::Named(_) => (
                quote! { #constructor { #(#field_members: #bindings),* } },
                quote! { #constructor { #(#field_members: #decoding),* } },
            ),
            Fields::Unnamed(_) => (quote! { #constructor(#(#bindings),*) }, quote! { #constructor(#(#decoding),*) }),
        };
        let decoded_fixed = match &case.fields {
            Fields::Unit => constructor,
            Fields::Named(_) => quote! { #constructor { #(#field_members: #decoding_fixed),* } },
            Fields::Unnamed(_) => quote! { #constructor(#(#decoding_fixed),*) },
        };
        let field_types: Vec<_> = case.fields.iter().map(|field| &field.ty).collect();
        // Only the active alternative contributes values. Fixed children are
        // counted here; dynamic children receive the shared budget individually.
        let known_cost = quote! { #nc::ValueCost::known_fields(&[#(<#field_types as #nc::ComValue>::FIXED_COST),*]) };
        fixed_costs.push(quote! { #nc::ValueCost::aggregate(&[#(<#field_types as #nc::ComValue>::FIXED_COST),*]) });
        if copied_tag.is_some() && !raw_fields.is_empty() {
            // repr(C, R) places one C record per populated alternative in a
            // union. Stable Rust cannot address enum fields via offset_of!.
            // Reconstruct that record from the native fields in declaration
            // order and compare it to the corresponding checked wire case.
            let native = names.fresh(&format!("__NcNativeCase{index}"));
            case_layouts.push(quote! {
                #[repr(C)]
                struct #native { #(#field_members: #field_types),* }
                #(#valid = #valid && <#field_types as #nc::ComValue>::BORROW_MATCHED_ABI_REPR;)*
                #(#valid = #valid && ::core::mem::offset_of!(#native, #field_members) == ::core::mem::offset_of!(#case_wire, #field_members);)*
                #valid = #valid && ::core::mem::size_of::<#native>() == ::core::mem::size_of::<#case_wire>();
                #valid = #valid && ::core::mem::align_of::<#native>() == ::core::mem::align_of::<#case_wire>();
            });
        }
        if raw_fields.is_empty() {
            raw_fields.push(quote! { /// Initialized placeholder for an empty raw record.
            pub empty: ::core::primitive::u8 });
            raw_values.push(quote! { empty: 0 });
        }
        wires.push(quote! {
            // Public raw fields use the bound field codecs, not native layout.
            #[doc(hidden)] #[repr(C)] #[derive(::core::clone::Clone, ::core::marker::Copy)]
            /// Raw fields for one structural value alternative.
            #visibility struct #case_wire { #(#raw_fields),* }
        });
        members.push(quote! { /// Read only when the corresponding tag has been validated.
        pub #member: #case_wire });
        storages.push(quote! { /// Typed backing storage for one selected alternative.
        #case_storage { #(#stored_fields),* } });
        let tag = &case.tag;
        let raw_value = quote! { #case_wire { #(#raw_values),* } };
        let constructed_wire = if is_enum {
            quote! { #wire_name { tag: #tag, payload: #union_name { #member: #raw_value } } }
        } else {
            raw_value
        };
        let stored = if inline {
            quote! { () }
        } else {
            quote! { #storage_name::#case_storage { #(#stored_values),* } }
        };
        encode.push(quote! { #pattern => {
            const #case_cost: ::core::option::Option<#nc::ValueCost> = #known_cost;
            #budget.aggregate(#case_cost.ok_or(#nc::NC_E_OUT_OF_RANGE)?, |#budget| {
                #(#encoding)* ::core::result::Result::Ok((#constructed_wire, #stored))
            })
        } });
        encode_prechecked.push(quote! { #pattern => { #(#encoding_fixed)* ::core::result::Result::Ok((#constructed_wire, #stored)) } });
        let read = (!bindings.is_empty()).then(|| {
            if is_enum {
                quote! { // SAFETY: this match arm validated the tag before selecting a payload.
                let #raw_record = unsafe { &#wire_input.payload.#member }; }
            } else {
                quote! { let #raw_record = #wire_input; }
            }
        });
        if inline {
            // Use the very same case selection and ordered fields for
            // validation. Never materialize a large native array on the stack.
            let check = quote! {
                #read
                #(
                    if !<#field_types as #nc::ComValue>::BORROW_ABI_REPR {
                        // SAFETY: the enclosing check admitted this active field.
                        unsafe { <#field_types as #nc::ComInlineValue>::validate_prechecked(&#raw_record.#field_members) }?;
                    }
                )*
                ::core::result::Result::Ok(())
            };
            validate_prechecked.push(if is_enum {
                quote! { #tag => { #check } }
            } else {
                check
            });
        }
        decode_prechecked.push(if is_enum {
            quote! { #tag => { #read ::core::result::Result::Ok(#decoded_fixed) } }
        } else {
            quote! { #read ::core::result::Result::Ok(#decoded_fixed) }
        });
        let decode_case = quote! {
            const #case_cost: ::core::option::Option<#nc::ValueCost> = #known_cost;
            #budget.aggregate(#case_cost.ok_or(#nc::NC_E_OUT_OF_RANGE)?, |#budget| {
                #read ::core::result::Result::Ok(#decoded)
            })
        };
        decode.push(if is_enum {
            quote! { #tag => { #decode_case } }
        } else {
            decode_case
        });
    }
    let tag_type = match copied_tag {
        Some(primitive) => quote! { ::core::primitive::#primitive },
        None => quote! { ::core::primitive::i64 },
    };
    // Widen the match only. A full u8 domain still needs warning-free
    // generated code, and negative proposed tags must remain negative.
    let match_tag = match copied_tag {
        Some(_) => quote! { <::core::primitive::i64 as ::core::convert::From<#tag_type>>::from(#wire_input.tag) },
        None => quote! { #wire_input.tag },
    };
    if copied_tag.is_some() {
        members.push(quote! {
            /// An empty variant initializes only the tag. Ignore all union bytes.
            pub inactive: ::core::mem::MaybeUninit<::core::primitive::u8>
        });
    }
    let tagged_wire = is_enum.then(|| {
        quote! {
            #[doc(hidden)] #[repr(C)] #[derive(::core::clone::Clone, ::core::marker::Copy)]
            /// Raw alternatives, inspected only after validating the active tag.
            #visibility union #union_name { #(#members),* }
            #[doc(hidden)] #[repr(C)] #[derive(::core::clone::Clone, ::core::marker::Copy)]
            /// Explicit integer tag and recursively lowered active payload.
            #visibility struct #wire_name {
                /// Declared variant discriminant; unknown values fail conversion.
                pub tag: #tag_type,
                /// Storage for the alternative selected by tag.
                pub payload: #union_name,
            }
        }
    });
    let storage_type = if inline {
        quote! { () }
    } else {
        quote! { #storage_name }
    };
    let storage = (!inline).then(|| {
        quote! {
            #[doc(hidden)]

            /// Concrete ownership of converted indirect fields; never erased.
            #visibility enum #storage_name { #(#storages),* }
        }
    });
    let decode_body = if is_enum {
        quote! { match #match_tag {
            #(#decode),*,
            // An unknown tag still consumes the enum root before being rejected.
            _ => #budget.value(|_| ::core::result::Result::Err(#nc::NC_E_INVALID_TAG)),
        } }
    } else {
        quote! { #(#decode)* }
    };
    // Both inline paths must reject an unknown tag before any payload read.
    let checked_body = |arms: &[TokenStream]| {
        if is_enum {
            quote! { match #match_tag { #(#arms),*, _ => ::core::result::Result::Err(#nc::NC_E_INVALID_TAG) } }
        } else {
            quote! { #(#arms)* }
        }
    };
    let decode_prechecked_body = checked_body(&decode_prechecked);
    let fixed_cost = if is_enum {
        quote! { #nc::ValueCost::alternatives(&[#(#fixed_costs),*]) }
    } else {
        fixed_costs[0].clone()
    };
    // Every inline child is statically checked below. A fallible custom
    // field remains fallible even inside an otherwise copied alternative.
    let inline_capability = inline.then(|| {
        let fields = cases.iter().flat_map(|case| case.fields.iter().map(|field| &field.ty));
        quote! {
            const INLINE: ::core::primitive::bool = true;
            const INFALLIBLE_INLINE: ::core::primitive::bool = {
                let mut #valid = true;
                #(#valid = #valid && <#fields as #nc::ComValue>::INFALLIBLE_INLINE;)*
                #valid
            };
        }
    });
    let borrow_wire = if copied_tag.is_some() {
        // Both views use the same ordinal order and integer tag. Matching
        // populated cases imply the same union alignment. An empty case has
        // no active payload, while a stored unit field fails its child proof.
        quote! {
            const BORROW_MATCHED_ABI_REPR: ::core::primitive::bool = {
                let mut #valid = true;
                #(#case_layouts)*
                #valid = #valid && ::core::mem::offset_of!(#wire_name, payload)
                    == ::core::mem::size_of::<#tag_type>().next_multiple_of(::core::mem::align_of::<#union_name>());
                #valid = #valid && ::core::mem::size_of::<Self>() == ::core::mem::size_of::<#wire_name>();
                #valid && ::core::mem::align_of::<Self>() == ::core::mem::align_of::<#wire_name>()
            };
        }
    } else if inline {
        let fields = cases.iter().flat_map(|case| case.fields.iter()).map(|field| &field.ty).collect::<Vec<_>>();
        let offsets = cases.iter().flat_map(|case| case.fields.iter().enumerate()).map(|(index, field)| {
            let application = field.ident.as_ref().map(|name| quote! { #name }).unwrap_or_else(|| {
                let index = syn::Index::from(index);
                quote! { #index }
            });
            let raw = field.ident.clone().unwrap_or_else(|| format_ident!("field_{index}"));
            quote! { ::core::mem::offset_of!(Self, #application) == ::core::mem::offset_of!(<Self as #nc::ComValue>::AbiRepr, #raw) }
        });
        // Sibling breadth must not become a recursively nested Syn binary tree.
        // Each statement remains shallow and preserves left-to-right short circuit.
        quote! {
            const BORROW_MATCHED_ABI_REPR: ::core::primitive::bool = {
                let mut #valid = true;
                #(#valid = #valid && (<#fields as #nc::ComValue>::BORROW_MATCHED_ABI_REPR || <#fields as #nc::ComValue>::BORROW_ABI_REPR);)*
                #valid = #valid && ::core::mem::size_of::<Self>() == ::core::mem::size_of::<<Self as #nc::ComValue>::AbiRepr>();
                #valid = #valid && ::core::mem::align_of::<Self>() == ::core::mem::align_of::<<Self as #nc::ComValue>::AbiRepr>();
                #(#valid = #valid && #offsets;)*
                #valid
            };
            const BORROW_ABI_REPR: ::core::primitive::bool = {
                // Skipping content checks on raw imports or outputs requires unrestricted bits.
                let mut #valid = <Self as #nc::ComValue>::BORROW_MATCHED_ABI_REPR;
                #(#valid = #valid && <#fields as #nc::ComValue>::BORROW_ABI_REPR;)*
                #valid
            };
        }
    } else {
        quote! {}
    };
    let direct_encode = inline.then(|| {
        quote! {
            if <Self as #nc::ComValue>::BORROW_ABI_REPR {
                // SAFETY: BORROW_ABI_REPR proves identical field offsets/size/alignment,
                // unrestricted initialized bits, and no ownership or conversion work.
                let #wire_input = unsafe { ::core::ptr::from_ref(self).cast::<<Self as #nc::ComValue>::AbiRepr>().read() };
                return ::core::result::Result::Ok((#wire_input, ()));
            }
        }
    });
    let direct_decode = inline.then(|| {
        quote! {
            if <Self as #nc::ComValue>::BORROW_ABI_REPR {
                // SAFETY: the recursive proof excludes bools/tags and equates every
                // active field layout. Padding stays padding in the copied value.
                return ::core::result::Result::Ok(unsafe { ::core::ptr::from_ref(#wire_input).cast::<Self>().read() });
            }
        }
    });
    let encode_source = if inline {
        quote! { *self }
    } else {
        quote! { self }
    };
    let inline_impl = inline.then(|| {
        let validation = checked_body(&validate_prechecked);
        quote! {
            // SAFETY: each field is inline and validated through the same
            // active case and child codec as decoding.
            unsafe impl #nc::ComInlineValue for #name {
                /// Checks an inline output element in place, visiting only active fields.
                unsafe fn validate_prechecked(#wire_input: &<Self as #nc::ComValue>::AbiRepr) -> ::core::result::Result<(), #nc::NcStatus> {
                    #validation
                }
            }
        }
    });
    let inline_checks = inline.then(|| {
        let types = cases.iter().flat_map(|case| case.fields.iter().map(|field| &field.ty));
        let check = names.fresh("__nc_require_inline");
        let fields = names.fresh("__nc_inline_fields");
        let parameter = names.fresh("__NcInline");
        quote! {
            const _: () = {
                const fn #check<#parameter: #nc::ComInlineValue>() {
                    ::core::assert!(<#parameter as #nc::ComValue>::INLINE, "a copied ABI field needs an allocation-free inline codec");
                }
                const fn #fields() { #(#check::<#types>();)* }
                #fields();
            };
        }
    });
    let binding_imports = names.binding_imports();
    quote! {
        // No binding imports or helper declarations enter the authored type scope.
        const _: () = {
        // Public associated types locate otherwise anonymous wire/storage helpers.
        #binding_imports
        #(#wires)* #tagged_wire #storage #inline_checks
        // SAFETY: only raw field representations cross COM; recursive conversion
        // validates tags and values before constructing application data.
        unsafe impl #nc::ComValue for #name {
            #borrow_wire
            const FIXED_COST: ::core::option::Option<#nc::ValueCost> = #fixed_cost;
            #inline_capability
            type AbiRepr = #wire_name;
            type KeepAlive = #storage_type;
            /// Retains the storage required by every recursively converted child.
            /// A bounded traversal shares accounting across all active fields.
            #[inline(never)]
            fn encode_value(&self, #budget: &mut #nc::ValueBudget) -> ::core::result::Result<(<Self as #nc::ComValue>::AbiRepr, <Self as #nc::ComValue>::KeepAlive), #nc::NcStatus> {
                match <Self as #nc::ComValue>::FIXED_COST {
                    ::core::option::Option::Some(#cost) => {
                        #budget.fixed(#cost)?;
                        // SAFETY: this exact allocation-free subtree has been charged.
                        unsafe { <Self as #nc::ComValue>::encode_prechecked(self) }
                    }
                    ::core::option::Option::None => match #encode_source { #(#encode),* },
                }
            }
            /// Selects the valid alternative before decoding any application field.
            /// A bounded traversal charges only the active fields.
            #[inline(never)]
            unsafe fn decode_value(#wire_input: &<Self as #nc::ComValue>::AbiRepr, #budget: &mut #nc::ValueBudget) -> ::core::result::Result<Self, #nc::NcStatus> {
                match <Self as #nc::ComValue>::FIXED_COST {
                    ::core::option::Option::Some(#cost) => {
                        #budget.fixed(#cost)?;
                        // SAFETY: raw backing satisfies this codec and cost was charged.
                        unsafe { <Self as #nc::ComValue>::decode_prechecked(#wire_input) }
                    }
                    ::core::option::Option::None => { #decode_body },
                }
            }
            /// Converts inline or exactly accounted fields with the same validators.
            #[inline]
            unsafe fn encode_prechecked(&self) -> ::core::result::Result<(<Self as #nc::ComValue>::AbiRepr, <Self as #nc::ComValue>::KeepAlive), #nc::NcStatus> {
                #direct_encode
                match #encode_source { #(#encode_prechecked),* }
            }
            /// Checks tags and selected fields for inline or exactly accounted conversions.
            #[inline]
            unsafe fn decode_prechecked(#wire_input: &<Self as #nc::ComValue>::AbiRepr) -> ::core::result::Result<Self, #nc::NcStatus> {
                #direct_decode
                #decode_prechecked_body
            }
        }
        impl #nc::ComValueType for #name {
            const VALUE_SIGNATURE: #nc::NcAbiDigest = #signature;
        }
        #inline_impl
        };
    }
}
