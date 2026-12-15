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
    /// Local used for decoding and for binding enum fields in a match arm.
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

    /// Initialize from a decoded local or the default for a skipped member.
    fn initializer(&self) -> TokenStream {
        if let Some(binding) = &self.binding {
            return quote!(#binding);
        }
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
    /// Construct a Rust or NCIDL record after all its saved members decode.
    pub fn record(&self, fields: &[Field], case: Option<&Ident>) -> (TokenStream, TokenStream) {
        let (write, read) = self.record_fields(fields, case.is_some());
        let case = case.map(|name| quote!(::#name));
        let members = fields.iter().map(|field| {
            let member = &field.member;
            let init = field.initializer();
            quote! { #member: #init }
        });
        (write, quote! { #read ::core::result::Result::Ok(Self #case { #(#members,)* }) })
    }

    /// Emit the direct writes and the local bindings used to construct the record.
    /// Only a named enum payload needs a separate value scope and match bindings.
    pub fn record_fields(&self, fields: &[Field], variant: bool) -> (TokenStream, TokenStream) {
        let Self { writer, reader, .. } = self;
        let mut writes = Vec::new();
        let mut reads = Vec::new();
        for field in fields {
            let Some(binding) = &field.binding else { continue };
            let label = field.label();
            let member = &field.member;
            let value = if variant { quote!(#binding) } else { quote!(&self.#member) };
            writes.push(quote! { #writer.write_field(#label, #value)?; });
            reads.push(quote! { let #binding = #reader.read_field(#label)?; });
        }
        let count = writes.len();
        let write = quote! { #writer.write_record(#count)?; #(#writes)* ::core::result::Result::Ok(()) };
        let read = quote! { #reader.read_record(#count)?; #(#reads)* };
        (write, if variant { self.payload(read) } else { read })
    }

    /// A compound enum payload occupies one nested value in the native reader.
    /// On error the whole read is terminal. Only a complete payload may leave.
    fn payload(&self, read: TokenStream) -> TokenStream {
        let reader = self.reader;
        quote! { #reader.enter_value()?; #read #reader.leave_value()?; }
    }

    /// One saved tuple member occupies the payload itself. Other arities use
    /// one counted sequence, including the empty tuple.
    pub fn tuple(&self, fields: &[Field], case: &Ident) -> (TokenStream, TokenStream) {
        let Self { writer, reader, .. } = self;
        let bindings = fields.iter().filter_map(|field| field.binding.as_ref()).collect::<Vec<_>>();
        let count = bindings.len();
        let values = fields.iter().map(Field::initializer);
        let mut write = quote! { #(#writer.write_value(#bindings)?;)* ::core::result::Result::Ok(()) };
        let mut read = quote! { #(let #bindings = #reader.read_element()?;)* };
        if count != 1 {
            write = quote! { #writer.write_sequence(#count)?; #write };
            read = self.payload(quote! { #reader.read_sequence(#count)?; #read });
        }
        (write, quote! { #read ::core::result::Result::Ok(Self::#case(#(#values,)*)) })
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
            writes.push(quote! { #pattern => { #writer.write_variant(#index, #name, #has_payload)?; #write } });
            reads.push(quote! { #index => { #read } });
        }
        (
            quote! { match self { #(#writes,)* } },
            quote! { match #reader.read_variant(&[#(#names),*])? {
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
    /// Typed constructor body, including any required value entry.
    pub read: TokenStream,
}

/// Check the generated Rust syntax independently of the host round trips.
/// Both object fields and anonymous enum payloads should use direct calls.
#[test]
fn generated_persisted_methods_have_no_closures() {
    use syn::{parse_quote, visit::Visit};

    #[derive(Default)]
    struct CheckMethods(usize);

    impl<'ast> Visit<'ast> for CheckMethods {
        fn visit_item_impl(&mut self, item: &'ast syn::ItemImpl) {
            if let Some((_, path, _)) = &item.trait_ {
                if path.segments.last().unwrap().ident == "Persisted" {
                    self.0 += 1;
                    syn::visit::visit_item_impl(self, item);
                }
            }
        }

        fn visit_expr_closure(&mut self, _: &'ast syn::ExprClosure) {
            panic!("unexpected closure in generated Persisted implementation");
        }
    }

    let object = super::expand_com_object(
        parse_quote!(after_deserialize = Self::rebuild),
        parse_quote!(
            struct Panel {
                rows: Vec<Row>,
                #[com_persist(skip)]
                count: usize,
            }
        ),
    );
    let row = super::expand_persisted_derive(parse_quote! {
        enum Row { Unit, One(u8), Pair(u8, u16), Named { width: u32 } }
    })
    .unwrap();
    let mut check = CheckMethods::default();
    check.visit_file(&syn::parse2(quote!(#object #row)).unwrap());
    assert_eq!(check.0, 2);
}
