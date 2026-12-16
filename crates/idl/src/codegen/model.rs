//! Normalized method model shared by parsing and code generation.
//!
//! `syn` syntax is lowered once into this representation so vtable generation,
//! safe wrappers and generated documentation all agree on
//! ownership and pointer shape. Keeping the original Rust type beside its ABI
//! type allows diagnostics and wrappers to use the source-level spelling.

use syn::{Attribute, Ident, Type};

/// One validated COM method after source syntax has been lowered.
pub struct AbiMethod {
    /// Method name, also used as the generated vtable field name.
    pub ident: Ident,
    /// User documentation propagated to generated safe and raw methods.
    pub doc_attrs: Vec<Attribute>,
    /// Borrowing permission required while dispatching the method.
    pub receiver: AbiReceiver,
    /// Parameters in source and vtable order.
    pub args: Vec<AbiArg>,
    /// Whether both Rust sides expose the native failure channel through ComResult.
    pub fallible: bool,
    /// Successful payload, including ordinary application enums.
    pub ok: AbiReturn,
}

/// Borrowing mode declared by one COM method receiver.
#[derive(Clone, Copy)]
pub enum AbiReceiver {
    /// The method observes its implementation through a shared borrow.
    Shared,
    /// The method may mutate its implementation through an exclusive borrow.
    Mutable,
}

/// One method parameter and its ABI lowering.
pub struct AbiArg {
    /// Source-level parameter identifier.
    pub ident: Ident,
    /// Positional local used only by generated wrappers, vtable slots and thunks.
    /// Separate from `ident` so source names never enter implementation scopes,
    /// including when expanded tokens are printed and reparsed without hygiene.
    pub binding: Ident,
    /// Rust type appearing in the safe trait method.
    pub rust_ty: Type,
    /// Raw type appearing in the generated C vtable slot.
    pub abi_ty: Type,
    /// Ownership and pointer transformation applied during lowering.
    pub kind: AbiArgKind,
}

/// Ownership/passing rule selected for a method parameter.
pub enum AbiArgKind {
    /// Required lifetime-bound borrow from a shared, weak or exclusive owner.
    OwnerBorrow {
        /// Source ownership and native pointer shape.
        source: crate::model::OwnerBorrowKind,
        /// Exact generated interface selected by the producer.
        interface_ty: Box<Type>,
    },
    /// Exclusive owner moved by value as an object/table pair on every status.
    ComBox,
    /// Concrete generated message borrowed through its own C record.
    BorrowedValue {
        /// Concrete application value whose checked wire is borrowed.
        value_ty: Box<Type>,
    },
    /// Tagged enum containing a borrowed case.
    TaggedBorrow {
        /// C tagged union and checked conversions, emitted once per enum.
        wire: proc_macro2::TokenStream,
    },
    /// ABI-safe scalar or aggregate passed directly by value.
    Plain,
    /// Call-scoped source buffer lowered to a const element pointer plus bounds.
    CopyFromBufferOffset {
        /// Application element supplied by the read-only buffer.
        element_ty: Box<Type>,
    },
    /// Write-only copied output lowered to offset, capacity, wire pointer and prefix-count pointer.
    OutputBuffer {
        /// Application element converted into each fresh output slot.
        element_ty: Box<Type>,
    },
    /// Call-scoped interface lowered to its raw object/table pair.
    ComRef {
        /// Access and presence promised by this borrowed input.
        access: InterfaceBorrow,
        /// Generated ABI interface type borrowed by the parameter.
        interface_ty: Box<Type>,
    },
}

/// The live interface borrow permitted by an input slot.
#[derive(Clone, Copy)]
pub enum InterfaceBorrow {
    /// Required shared access.
    Shared,
    /// Required exclusive access, supplied by a live mutable borrow source.
    Mutable,
}

/// Successful method return and its ABI lowering.
pub struct AbiReturn {
    /// NCIDL success type carried by the generated Rust result.
    pub rust_ty: Type,
    /// Raw output-pointee type, or unit for a status-only method.
    pub abi_ty: Type,
    /// Ownership and output-slot transformation applied during lowering.
    pub kind: AbiReturnKind,
}

/// Ownership/passing rule selected for a successful return.
pub enum AbiReturnKind {
    /// Status-only completion with no output pointer.
    Void,
    /// ABI-safe value returned through an output pointer.
    Plain,
    /// A tagged output with an owning case. The emitted wire defines raw
    /// ownership and checked copied conversions for all other cases.
    TaggedSharedOwner { wire: proc_macro2::TokenStream },
    /// Receiver-bound interface borrow issued without ownership transfer.
    BorrowedResult {
        /// Exact interface marker of the borrowed result.
        interface_ty: Box<Type>,
        /// Whether the borrow source supplies an exclusive reborrow.
        mutable: bool,
    },
    /// Enum with a borrowed case and a receiver-bound lifetime.
    TaggedBorrow {
        /// C tagged union and checked conversions, emitted once per enum.
        wire: proc_macro2::TokenStream,
        /// At least one borrowed case requires exclusive access.
        mutable: bool,
    },
    /// Enum with a borrowed case delivered through a synchronous callback.
    ScopedBorrow {
        /// True when ComResult itself supplies the borrow case.
        direct: bool,
        /// C tagged union and checked conversions, emitted once per enum.
        wire: proc_macro2::TokenStream,
        /// At least one borrowed case requires exclusive access.
        mutable: bool,
    },
    /// Owned interface reference transferred through an output pointer.
    Owned(OwnerReturnKind),
}

/// Admitted native output slots for object-valued method results.
#[derive(Clone, Copy)]
pub enum OwnerReturnKind {
    /// One required typed shared owner.
    Arc,
    /// The required typed exclusive owner.
    Box,
    /// One required typed shared weak token.
    Weak,
}

/// Supplying entry in one direct parent's already-deduplicated projection order.
#[derive(Clone, Copy)]
pub struct ParentProjection {
    /// Position in the authored direct-base list.
    pub direct: usize,
    /// Position in that parent's identity and typed implementation arrays.
    pub entry: usize,
}

/// Complete callable contract supplied by the bound IDL graph.
/// Identity, signature and bases are required resolved data, never syntax options.
pub struct InterfacePlan {
    /// Whether an authored or inherited slot needs exclusive implementation access.
    pub requires_exclusive: bool,
    /// Public implementation trait name, retaining the compiler's source location.
    pub name: Ident,
    /// Visibility of every public companion emitted for this declaration.
    pub visibility: syn::Visibility,
    /// Declaration documentation and source-navigation attributes.
    pub docs: Vec<Attribute>,
    /// Canonical non-nil callable identity validated by the resolver.
    pub id: neocogi_com::NcGuid,
    /// Computed declaration signature in the current canonical grammar.
    pub signature: [u8; 32],
    /// Minimum threading capability promised by this interface.
    pub threading: crate::Threading,
    /// Ordered bound implementation paths; first entry supplies the physical prefix.
    pub bases: Vec<syn::Path>,
    /// Inherited projections in first-supplier order. The owning interface is implicit.
    pub inherited_projections: Vec<ParentProjection>,
    /// Scoped getter declarers on the physical first-base path, nearest first.
    pub scoped_prefixes: Vec<neocogi_com::NcGuid>,
    /// One authoritative ownership/wire plan for traits, calls and descriptions.
    pub methods: Vec<AbiMethod>,
}

impl AbiMethod {
    /// Both Rust sides expose precisely the declared type. Only a bundled
    /// method-root status result can also receive a native call failure.
    pub(super) fn rust_result(&self, nc: &syn::Path, value: impl quote::ToTokens) -> proc_macro2::TokenStream {
        if self.fallible {
            quote::quote! { #nc::ComResult<#value, #nc::NcStatus> }
        } else {
            quote::quote! { #value }
        }
    }

    /// Plain unit uses Rust's implicit unit return on both sides.
    pub(super) fn return_clause(&self, nc: &syn::Path, value: &Type) -> proc_macro2::TokenStream {
        if matches!(self.ok.kind, AbiReturnKind::Void) {
            return proc_macro2::TokenStream::new();
        }
        let result = self.rust_result(nc, value);
        quote::quote! { -> #result }
    }

    /// Every tagged method result has storage, including an explicit unit success.
    pub(super) fn wire_type(&self, nc: &syn::Path) -> Type {
        let wire = &self.ok.abi_ty;
        if self.fallible {
            syn::parse_quote!(#nc::NcMethodResult<#wire>)
        } else {
            wire.clone()
        }
    }
}
