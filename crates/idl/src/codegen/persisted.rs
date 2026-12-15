//! Typed object-stream operations shared by Rust derives and NCIDL values.
//! Each frontend supplies the concrete member types, including any projected
//! weak slots. These emitters own the record and variant framing in both directions.

use proc_macro2::TokenStream;
use quote::{quote, quote_spanned};
use syn::{Ident, Member, Path, spanned::Spanned};

/// An authored member, including its position when intervening fields are skipped.
pub(crate) struct Field {
    /// Rust identifier or zero-based physical tuple position.
    pub member: Member,
    /// Resolved field syntax, preserving source spans for trait diagnostics.
    pub ty: TokenStream,
    /// Only saved fields bind a value in the generated writer.
    pub binding: Option<Ident>,
}

impl Field {
    /// Record keys use unescaped source names or decimal Rust tuple positions.
    pub fn label(&self) -> String {
        match &self.member {
            Member::Named(name) => name.to_string().trim_start_matches("r#").to_owned(),
            Member::Unnamed(index) => index.index.to_string(),
        }
    }

    /// A skipped member is never borrowed while writing.
    pub fn pattern(&self) -> TokenStream {
        self.binding.as_ref().map_or_else(|| quote!(_), |name| quote!(#name))
    }

    /// Build a skipped member locally without any persistence bound.
    fn default_value(&self) -> TokenStream {
        let ty = &self.ty;
        quote_spanned!(ty.span()=> <#ty as ::core::default::Default>::default())
    }
}

/// Refer directly to the member's associated constant. No generated where
/// clauses force trait resolution to expand a recursive member indefinitely.
pub(super) fn metadata(fields: &[Field], nc: &Path) -> TokenStream {
    let descriptions = fields.iter().filter(|field| field.binding.is_some()).map(|field| {
        let label = field.label();
        let ty = &field.ty;
        quote_spanned! {ty.span()=> #nc::idl_metadata::FieldMetadata {
            name: #label, ty: <#ty as #nc::persistence::Persisted>::TYPE,
        }}
    });
    quote!(&[#(#descriptions,)*])
}

/// A pair of already-hygienic writer and reader bindings for a single impl.
pub(crate) struct Stream<'a> {
    /// SDK path in the consuming crate.
    pub nc: &'a Path,
    /// Mutable ObjectWriter parameter.
    pub writer: &'a Ident,
    /// Mutable ObjectReader parameter.
    pub reader: &'a Ident,
}

impl Stream<'_> {
    /// Construct an ordinary Rust or NCIDL record after all its saved members decode.
    pub fn record(&self, fields: &[Field], constructor: TokenStream) -> (TokenStream, TokenStream) {
        let members = fields.iter().map(|field| {
            let member = &field.member;
            let init = field.binding.as_ref().map_or_else(|| field.default_value(), |binding| quote!(#binding));
            quote! { #member: #init }
        });
        self.record_with(fields, quote!(#constructor { #(#members,)* }))
    }

    /// Emit both operations from the same saved bindings. A COM class can supply
    /// an initializer with conditional skipped fields without changing its record.
    pub fn record_with(&self, fields: &[Field], construct: TokenStream) -> (TokenStream, TokenStream) {
        let Self { nc, writer, reader } = self;
        let mut writes = Vec::new();
        let mut reads = Vec::new();
        for field in fields {
            let Some(binding) = &field.binding else { continue };
            let label = field.label();
            let ty = &field.ty;
            writes.push(quote! { #writer.field(#label, |#writer| <#ty as #nc::persistence::Persisted>::write(#binding, #writer))?; });
            reads.push(quote! { let #binding = #reader.required(#label, <#ty as #nc::persistence::Persisted>::read)?; });
        }
        let count = writes.len();
        (
            quote! { #writer.record(#count, |#writer| { #(#writes)* ::core::result::Result::Ok(()) }) },
            quote! { #reader.record(#count, |#reader| { #(#reads)* ::core::result::Result::Ok(#construct) }) },
        )
    }

    /// Exactly one saved tuple element is a direct payload. Zero or multiple
    /// saved elements occupy a counted sequence inside the active variant.
    pub fn tuple(&self, fields: &[Field], case: &Ident) -> (TokenStream, TokenStream) {
        let Self { nc, writer, reader } = self;
        let count = fields.iter().filter(|field| field.binding.is_some()).count();
        let writes = fields.iter().filter_map(|field| {
            let ty = &field.ty;
            let binding = field.binding.as_ref()?;
            Some(quote! { #writer.element(|#writer| <#ty as #nc::persistence::Persisted>::write(#binding, #writer))?; })
        });
        let reads = fields.iter().map(|field| {
            let ty = &field.ty;
            if field.binding.is_some() {
                quote! { #reader.with_value(<#ty as #nc::persistence::Persisted>::read)? }
            } else {
                field.default_value()
            }
        });
        let write = quote! { #(#writes)* ::core::result::Result::Ok(()) };
        let read = quote! { ::core::result::Result::Ok(Self::#case(#(#reads,)*)) };
        if count == 1 {
            (write, read)
        } else {
            (
                quote! { #writer.sequence(#count, |#writer| { #write }) },
                quote! { #reader.with_value(|#reader| { #reader.fixed_sequence(#count, |#reader| #read) }) },
            )
        }
    }

    /// The name, ordinal and arity used for dispatch must agree on both sides.
    pub fn variants(&self, cases: &[Case]) -> (TokenStream, TokenStream) {
        let Self { nc, writer, reader } = self;
        let mut names = Vec::new();
        let mut writes = Vec::new();
        let mut reads = Vec::new();
        for Case {
            index,
            name,
            has_payload,
            pattern,
            write,
            read,
        } in cases
        {
            names.push(quote! { (#name, #has_payload) });
            writes.push(quote! { #pattern => #writer.variant(#index, #name, #has_payload, |#writer| { #write }) });
            reads.push(quote! { #index => #read });
        }
        (
            quote! { match self { #(#writes,)* } },
            quote! { match #reader.variant(&[#(#names),*])? {
                #(#reads,)*
                _ => ::core::result::Result::Err(#nc::NC_E_INVALID_ARG),
            } },
        )
    }
}

/// One resolved case before generating the two dispatch matches.
pub(crate) struct Case {
    /// Declaration ordinal on the wire.
    pub index: u32,
    /// Authored case name without Rust escaping.
    pub name: String,
    /// True for tuple and record cases, including empty aggregates.
    pub has_payload: bool,
    /// Borrowing match pattern binding each saved member.
    pub pattern: TokenStream,
    /// Scoped payload writer.
    pub write: TokenStream,
    /// Typed constructor expression, including any required value entry.
    pub read: TokenStream,
}
