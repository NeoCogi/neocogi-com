//! Recursive conversion between application values and checked COM wire fields.
//!
//! The wire contains raw values that can be inspected before constructing Rust
//! booleans, enums, or owned containers. Producer storage is statically typed and
//! remains owned by the call guard. No application model or allocation crosses
//! the boundary, and no erased allocation registry participates in conversion.

use core::{marker::PhantomData, mem::MaybeUninit};
use crate::{
    ComOption, ComResult, ValueCost, NcStatus, NC_E_INVALID_ARG, NC_E_INVALID_TAG, NC_E_OUT_OF_RANGE, NC_E_POINTER,
    lang::{ComOptionTag, ComResultTag},
};
#[cfg(feature = "alloc")]
use alloc::{string::String, vec::Vec};
#[cfg(feature = "alloc")]
use crate::NC_E_OUT_OF_MEMORY;

/// Default cumulative copied/temporary storage allowed for one value conversion.
pub const MAX_VALUE_BYTES: usize = 8 * 1024 * 1024;
/// Default cumulative number of values visited in one conversion.
pub const MAX_VALUE_COUNT: usize = 1_000_000;
/// Default maximum number of values on a root-to-leaf conversion path.
pub const MAX_VALUE_DEPTH: usize = 64;

/// One conversion's finite resource policy and traversal state.
/// Shared mutable access passes down the generated value graph; child codecs do
/// not silently reset the budget when entering a named record or enum payload.
pub struct ValueBudget {
    /// Remaining storage bytes, charged before allocation or copying.
    bytes: usize,
    /// Remaining logical values, including empty aggregates and unit values.
    values: usize,
    /// Remaining depth available below the current traversal position.
    depth: usize,
}
impl ValueBudget {
    /// Selects explicit storage, cumulative-value, and nesting bounds.
    pub const fn new(bytes: usize, values: usize, depth: usize) -> Self {
        Self { bytes, values, depth }
    }
    /// Charges one value and restores the nesting allowance after its children.
    pub fn value<T>(&mut self, operation: impl FnOnce(&mut Self) -> Result<T, NcStatus>) -> Result<T, NcStatus> {
        if self.values == 0 || self.depth == 0 {
            return Err(NC_E_OUT_OF_RANGE);
        }
        self.values -= 1;
        self.depth -= 1;
        let result = operation(self);
        self.depth += 1;
        result
    }
    /// Counts one entire allocation-free value, including its nested fields.
    /// Fixed preflight consumes the exact count once and observes the same depth
    /// bound without entering each descendant. Failure may leave the budget spent;
    /// callers must discard a failed conversion rather than reuse its partial work.
    #[inline(always)]
    pub fn fixed(&mut self, cost: ValueCost) -> Result<(), NcStatus> {
        if self.depth < cost.depth {
            return Err(NC_E_OUT_OF_RANGE);
        }
        self.values = self.values.checked_sub(cost.values).ok_or(NC_E_OUT_OF_RANGE)?;
        Ok(())
    }
    /// Counts an aggregate and all of its known fixed fields together.
    ///
    /// Generated code converts those fields with their prepaid validators and
    /// passes this budget to every remaining dynamic field. Descending one level
    /// keeps those dynamic fields at the same depth as an ordinary traversal.
    #[doc(hidden)]
    pub fn aggregate<T>(&mut self, cost: ValueCost, operation: impl FnOnce(&mut Self) -> Result<T, NcStatus>) -> Result<T, NcStatus> {
        self.fixed(cost)?;
        // Every aggregate cost includes its root, so preflight ensured depth > 0.
        self.depth -= 1;
        let result = operation(self);
        self.depth += 1;
        result
    }
    /// Prepays only exact element costs in a shared recursive traversal.
    /// An upper bound cannot spend this parent's remainder: inactive alternatives
    /// must leave their allowance available to later actual siblings.
    #[cfg(feature = "alloc")]
    fn exact_elements<T: ComValue>(&mut self, len: usize) -> Result<bool, NcStatus> {
        match T::FIXED_COST {
            Some(cost) => {
                self.fixed(cost.elements(len).ok_or(NC_E_OUT_OF_RANGE)?)?;
                Ok(true)
            }
            None => Ok(false),
        }
    }
    /// Charges an allocation/copy before touching producer-controlled storage.
    pub fn bytes(&mut self, amount: usize) -> Result<(), NcStatus> {
        self.bytes = self.bytes.checked_sub(amount).ok_or(NC_E_OUT_OF_RANGE)?;
        Ok(())
    }
    /// Preflights a sequence's minimum work and checked element storage size.
    pub fn sequence<T>(&mut self, len: usize) -> Result<(), NcStatus> {
        if len > self.values {
            return Err(NC_E_OUT_OF_RANGE);
        }
        self.bytes(len.checked_mul(core::mem::size_of::<T>().max(1)).ok_or(NC_E_OUT_OF_RANGE)?)
    }
}
impl Default for ValueBudget {
    /// Uses the same finite defaults for producer encoding and receiver decoding.
    #[inline(always)]
    fn default() -> Self {
        Self::new(MAX_VALUE_BYTES, MAX_VALUE_COUNT, MAX_VALUE_DEPTH)
    }
}

/// Recursively checked conversion between a Rust value and its COM ABI representation.
///
/// # Safety
/// `AbiRepr` has a concrete C field layout with no references or drop glue.
/// Raw scalars and discriminants use types that permit invalid proposed values.
/// For active interface fields, the producer supplies the required representation
/// and exact interface before any typed wire read.
/// The source borrow and the returned `KeepAlive` together
/// keep every pointer in `AbiRepr` live through the call. Decoding validates raw
/// tags and fields before constructing Rust values and acquires all retained data.
/// Moving `AbiRepr`, `KeepAlive` or their call guard must preserve those pointees.
/// Decoder inputs borrow the raw record and active text/element regions; those
/// shared regions remain live and immutable throughout conversion, including
/// reentrant acquisition callbacks (with normal UnsafeCell rules). Referenced
/// COM objects and weak tokens retain their own access and lifecycle contracts,
/// including each field's signed threading permission for retained projections,
/// applicable retain/release operations, promotion and delayed deallocation.
pub unsafe trait ComValue: Sized + 'static {
    /// True only when `Self` and `AbiRepr` have identical layout and all initialized
    /// bit patterns require no content validation, ownership, or conversion.
    /// The unsafe implementor must prove this for every field recursively.
    const BORROW_ABI_REPR: bool = false;
    /// Proves that typed inputs and producer-valid outputs can share this raw layout.
    ///
    /// If true, every valid Rust value must already provide valid ABI storage
    /// for the declared type. In reverse, producer-valid ABI storage must be
    /// directly borrowable as `Self`, including its active fields. This proves
    /// equal size, alignment, discriminants and active field offsets, with no
    /// conversion, allocation or ownership action. The producer initializes
    /// the active fields, and the proof may not depend on reading padding or
    /// inactive storage. For inline values a successful check must mean the
    /// original bytes already represent the decoded value, without normalization,
    /// reference acquisition or cleanup. Checked raw output may be validated in place.
    /// An explicit raw import still needs `BORROW_ABI_REPR`
    /// to borrow arbitrary initialized raw values without checking contents.
    #[doc(hidden)]
    const BORROW_MATCHED_ABI_REPR: bool = Self::BORROW_ABI_REPR;
    /// Exact cost when every active alternative has the same allocation-free shape.
    /// Some(cost) promises that the hidden fixed converters validate the same raw
    /// fields as ordinary conversion without allocating or visiting dynamic data.
    const FIXED_COST: Option<ValueCost> = None;
    /// Upper bound for allocation-free shapes, including differing enum alternatives.
    ///
    /// Inline conversion can omit bookkeeping when every possible shape fits
    /// its budget and otherwise counts the actual value. A converted output
    /// buffer uses this bound to admit its entire capacity before invocation.
    /// Both prechecked converters must work for every active shape covered here.
    /// With that bound prepaid, valid native values cannot fail resource admission;
    /// decoding still rejects invalid raw contents. Neither converter may allocate.
    const MAX_COST: Option<ValueCost> = Self::FIXED_COST;
    /// Call-scoped ABI representation, recursively composed of raw fields.
    type AbiRepr: Copy;
    /// Owns any converted indirect data needed to keep `AbiRepr` pointers valid.
    /// Direct borrows still rely on the source value. Use `()` when encoding
    /// produces no owned data to retain.
    type KeepAlive;
    /// Encodes this value and returns the temporary allocations in `KeepAlive`.
    fn encode_value(&self, budget: &mut ValueBudget) -> Result<(Self::AbiRepr, Self::KeepAlive), NcStatus>;
    /// Converts fields after their resource requirements have been checked.
    /// This is macro infrastructure, not an alternative unchecked wire format.
    ///
    /// # Safety
    /// In a shared recursive traversal, the exact FIXED_COST must be charged.
    /// A MAX_COST proof is permitted only for a complete isolated conversion or
    /// an admitted fresh output region whose remaining budget has no other user.
    /// An upper bound must never spend hypothetical payload costs needed by siblings.
    /// Every active child must have a finite allocation-free MAX_COST. Content
    /// validation remains required even though budget bookkeeping is omitted.
    #[doc(hidden)]
    unsafe fn encode_prechecked(&self) -> Result<(Self::AbiRepr, Self::KeepAlive), NcStatus> {
        unreachable!("unbounded codec cannot use prechecked conversion")
    }
    /// Validates raw fields after proving the entire conversion fits its budget.
    ///
    /// # Safety
    /// The caller must satisfy decode_value's memory contract and encode_prechecked's
    /// resource preflight contract. Restricted boolean/tag values still require checks.
    #[doc(hidden)]
    unsafe fn decode_prechecked(_wire: &Self::AbiRepr) -> Result<Self, NcStatus> {
        unreachable!("unbounded codec cannot use prechecked conversion")
    }
    /// Borrows a raw value and acquires independent application-owned contents.
    ///
    /// # Safety
    /// Active raw storage and pointees must be initialized, aligned, readable,
    /// and live for this call. Shared raw regions cannot be mutated during the
    /// conversion. An active `ComArc<I>` field provides a live object/table pair for
    /// exactly `I`. The selected vtable and the implementation's interface tables and code stay live for each acquired owner.
    /// An active `ComWeak<I>` field provides one retained control pointer for `I`.
    /// Its target may already have expired. The control and its cleanup code stay
    /// live through final weak release. Each field obeys its signed access mode.
    /// These memory obligations do not require raw boolean/tag values to be valid.
    unsafe fn decode_value(wire: &Self::AbiRepr, budget: &mut ValueBudget) -> Result<Self, NcStatus>;
}

/// A named value's compiler-assigned identity, independent of its ownership.
pub trait ComValueType {
    /// Complete resolved IDL revision of this value and its referenced types.
    const VALUE_SIGNATURE: crate::NcAbiDigest;
}

/// An inline value whose wire has no borrowed storage or transferred ownership.
///
/// # Safety
/// The wire is self-contained and can be returned through a copied ABI out slot.
/// Dropping the original application value cannot invalidate any wire field.
/// Validation must accept exactly the values accepted by the prepaid decoder.
/// With a matched layout, success permits publishing the same storage as Self.
pub unsafe trait ComInlineValue: ComValue + Copy {
    /// Checks a raw output element without constructing a whole aggregate.
    /// Scalars use their ordinary decoder. Aggregates walk active children to
    /// keep stack usage independent of fixed array length.
    ///
    /// # Safety
    /// The wire has initialized active fields, and the caller has prepaid its
    /// full conversion cost. Padding and inactive storage may be uninitialized.
    #[doc(hidden)]
    unsafe fn validate_prechecked(wire: &Self::AbiRepr) -> Result<(), NcStatus> {
        if Self::BORROW_ABI_REPR {
            return Ok(());
        }
        // SAFETY: validation and decoding have identical input requirements.
        unsafe { Self::decode_prechecked(wire) }.map(|_| ())
    }
}

/// Admits a fresh output region and every possible converted element at its capacity.
/// Native and wire storage retain the existing conversion byte/count/depth limits. Native and wire
/// sizes may differ, including across independently compiled implementations;
/// both sides check their local representation before implementation code uses the buffer.
#[doc(hidden)]
pub fn check_buffer_output<T: ComInlineValue>(len: u64) -> Result<(), NcStatus> {
    checked_output_count::<T>(len).map(|_| ())
}

/// Converts the wire capacity once and returns the count admitted for borrowing.
pub(crate) fn checked_output_count<T: ComInlineValue>(len: u64) -> Result<usize, NcStatus> {
    let count = usize::try_from(len).map_err(|_| NC_E_OUT_OF_RANGE)?;
    check_output_capacity::<T>(count)?;
    Ok(count)
}

/// Checks both local representations before reservation or dispatch. Identity
/// buffers still need representable extents even though conversion costs nothing.
pub(crate) fn check_output_capacity<T: ComInlineValue>(count: usize) -> Result<(), NcStatus> {
    for size in [core::mem::size_of::<T>(), core::mem::size_of::<T::AbiRepr>()] {
        count.checked_mul(size).filter(|bytes| *bytes <= isize::MAX as usize).ok_or(NC_E_OUT_OF_RANGE)?;
    }
    match T::BORROW_ABI_REPR {
        // Identity buffers have no conversion or allocation at completion.
        true => Ok(()),
        false => {
            let cost = T::MAX_COST.and_then(|cost| cost.elements(count)).ok_or(NC_E_OUT_OF_RANGE)?;
            let mut budget = ValueBudget::default();
            budget.sequence::<T>(count)?;
            ValueBudget::default().sequence::<T::AbiRepr>(count)?;
            budget.fixed(cost)
        }
    }
}

/// Guard for a value's raw record and its call-scoped backing storage.
///
/// A producer created by [`Self::new`] owns temporary wire storage and borrows
/// original string/interface backing through `'a`. A receiver reconstructed by
/// [`Self::from_raw`] borrows the producer's backing storage for the call only.
/// COM parameter declarations must use `NcValueRef<'_, T>`; receivers acquire an
/// owned `T` with [`Self::to_owned`] before retaining data or posting it to a queue.
/// Even a static application value can require a temporary array of wire records:
/// a static source lifetime on a producer guard never grants the receiver a static
/// borrow of those records. The macro enforces this at the declaration boundary.
pub struct NcValueRef<'a, T: ComValue> {
    /// Raw record passed only to the synchronous COM call.
    wire: T::AbiRepr,
    /// Encoding owns storage; raw receiver reconstruction borrows producer storage.
    _storage: Option<T::KeepAlive>,
    /// Keeps original application allocations live for the complete call guard.
    owner: PhantomData<&'a T>,
}
impl<'a, T: ComValue> NcValueRef<'a, T> {
    /// Prepares a checked wire value, propagating bounded allocation failures.
    pub fn new(value: &'a T) -> Result<Self, NcStatus> {
        let (wire, storage) = value.encode_value(&mut ValueBudget::default())?;
        Ok(Self {
            wire,
            _storage: Some(storage),
            owner: PhantomData,
        })
    }
    /// Acquires a fully validated application value before producer storage expires.
    pub fn to_owned(&self) -> Result<T, NcStatus> {
        // SAFETY: construction retains the application borrow and wire storage;
        // raw construction requires the equivalent active-field memory contract.
        unsafe { T::decode_value(&self.wire, &mut ValueBudget::default()) }
    }
    /// Borrows the raw record while this guard retains its typed backing storage.
    pub fn as_ptr(&self) -> *const T::AbiRepr {
        &self.wire
    }
    /// Imports a proposed wire pointer after checking its shape.
    ///
    /// # Safety
    /// A pointer that passes the null and alignment checks must refer to initialized,
    /// readable wire storage.
    /// Active pointees must satisfy [`ComValue::decode_value`] for all of `'a`,
    /// including every nested allocation retained by the producer's wire storage.
    /// The returned guard does not own that storage; `'a` must not outlive it.
    /// Each active `NcSharedBorrow` supplies its live object/table pair.
    /// Each active `NcSharedWeakBorrow` supplies its retained control pointer,
    /// including when the target has expired.
    /// `to_owned` checks proposed raw scalar and tag values.
    pub unsafe fn from_raw(pointer: *const T::AbiRepr) -> Result<Self, NcStatus> {
        if pointer.is_null() {
            return Err(NC_E_POINTER);
        }
        if !pointer.is_aligned() {
            return Err(NC_E_INVALID_ARG);
        }
        // SAFETY: the pointer passed both checks and the caller supplies live wire storage.
        Ok(unsafe { Self::from_wire(&*pointer) })
    }

    /// Borrows an initialized wire record supplied by a matched generated call.
    ///
    /// # Safety
    /// The record and all active pointees meet the lifetime, interface and
    /// access requirements of [`Self::from_raw`] for `'a`.
    #[doc(hidden)]
    pub unsafe fn from_wire(wire: &'a T::AbiRepr) -> Self {
        Self {
            wire: *wire,
            _storage: None,
            owner: PhantomData,
        }
    }
}

/// Implements scalar leaves whose initialized bit patterns are all valid.
macro_rules! scalar_values {
    ($($ty:ty),* $(,)?) => {$(
        // SAFETY: these primitive wire values have no restricted bit patterns,
        // borrowed fields, or ownership obligations.
        unsafe impl ComValue for $ty {
            const BORROW_ABI_REPR: bool = true;
            const FIXED_COST: Option<ValueCost> = Some(ValueCost::SCALAR);
            type AbiRepr = Self;
            type KeepAlive = ();
            /// Counts this scalar and copies its unrestricted value.
            fn encode_value(&self, budget: &mut ValueBudget) -> Result<(Self, ()), NcStatus> {
                budget.value(|_| Ok((*self, ())))
            }
            /// Counts the scalar before accepting any initialized bit pattern.
            unsafe fn decode_value(wire: &Self, budget: &mut ValueBudget) -> Result<Self, NcStatus> {
                budget.value(|_| Ok(*wire))
            }
            /// Copies a scalar whose resource requirements were already checked.
            unsafe fn encode_prechecked(&self) -> Result<(Self, ()), NcStatus> { Ok((*self, ())) }
            /// Accepts unrestricted scalar bits after the enclosing resource check.
            unsafe fn decode_prechecked(wire: &Self) -> Result<Self, NcStatus> { Ok(*wire) }
        }
        // SAFETY: primitive scalar wires are self-contained copied values.
        unsafe impl ComInlineValue for $ty {}
    )*};
}
scalar_values!(u8, u16, u32, u64, usize, i8, i16, i32, i64, isize, f32, f64, crate::NcGuid, crate::NcStatus);

// SAFETY: boolean wire storage is an unrestricted byte, checked before conversion.
unsafe impl ComValue for bool {
    // Rust bool uses the same byte layout. A matched producer supplies 0 or 1.
    const BORROW_MATCHED_ABI_REPR: bool = same_size_and_alignment::<Self, Self::AbiRepr>();
    const FIXED_COST: Option<ValueCost> = Some(ValueCost::SCALAR);
    type AbiRepr = u8;
    type KeepAlive = ();
    /// Counts the boolean and lowers its known Rust value to a valid wire byte.
    fn encode_value(&self, budget: &mut ValueBudget) -> Result<(u8, ()), NcStatus> {
        budget.value(|_| Ok((u8::from(*self), ())))
    }
    /// Counts this leaf and validates its raw byte before constructing a Rust value.
    unsafe fn decode_value(wire: &u8, budget: &mut ValueBudget) -> Result<Self, NcStatus> {
        budget.value(|_| unsafe { Self::decode_prechecked(wire) })
    }
    /// Encodes the sole active leaf after its enclosing resource check.
    unsafe fn encode_prechecked(&self) -> Result<(u8, ()), NcStatus> {
        Ok((u8::from(*self), ()))
    }
    /// Rejects invalid raw bytes even when no budget bookkeeping is needed.
    unsafe fn decode_prechecked(wire: &u8) -> Result<Self, NcStatus> {
        match wire {
            0 => Ok(false),
            1 => Ok(true),
            _ => Err(NC_E_INVALID_ARG),
        }
    }
}
// SAFETY: boolean wire bytes do not borrow any source storage.
unsafe impl ComInlineValue for bool {}

const OPTION_NONE_TAG: i64 = ComOptionTag::None as i64;
const OPTION_SOME_TAG: i64 = ComOptionTag::Some as i64;
const RESULT_OK_TAG: i64 = ComResultTag::Ok as i64;
const RESULT_ERR_TAG: i64 = ComResultTag::Err as i64;

/// The size and alignment parts of a layout proof. Callers also prove validity and offsets.
const fn same_size_and_alignment<T, W>() -> bool {
    core::mem::size_of::<T>() == core::mem::size_of::<W>() && core::mem::align_of::<T>() == core::mem::align_of::<W>()
}

/// Raw payload of a [`ComOption`] represented as an ordinary ABI enum.
#[repr(C)]
#[derive(Clone, Copy)]
pub union ValueOptionPayload<W: Copy> {
    /// Unit storage for the absent arm. Decoding does not inspect this byte.
    pub none: u8,
    /// The initialized child when the containing enum has tag one.
    pub some: W,
    /// A typed `None` initializes only the tag. As in generated enums, one
    /// uninitialized byte suffices to represent an inactive union. The other
    /// arms already determine its size and alignment. Repeating W here makes
    /// layout validation traverse both copies at every nested option level.
    #[doc(hidden)]
    pub inactive: MaybeUninit<u8>,
}

/// Raw ABI record for a [`ComOption`]. The tag identifies the active arm.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueOption<W: Copy> {
    /// Zero selects `None` and one selects `Some`.
    pub tag: i64,
    /// The child is initialized only when the tag selects `Some`.
    pub payload: ValueOptionPayload<W>,
}

impl<W: Copy> ValueOption<W> {
    /// Encodes absence or moves the initialized child into the present arm.
    pub fn from_option(value: Option<W>) -> Self {
        match value {
            None => Self {
                tag: OPTION_NONE_TAG,
                payload: ValueOptionPayload { none: 0 },
            },
            Some(some) => Self {
                tag: OPTION_SOME_TAG,
                payload: ValueOptionPayload { some },
            },
        }
    }

    /// Gets the child value after validating the tag.
    ///
    /// # Safety
    ///
    /// Tag one supplies an initialized W valid to inspect under the declaring
    /// slot's ownership or borrowing contract. Other tags transfer no payload.
    pub unsafe fn into_option(self) -> Result<Option<W>, NcStatus> {
        // SAFETY: the caller supplies the initialized present payload.
        unsafe { self.as_option() }.map(|value| value.copied())
    }

    /// Borrows the selected child. The caller supplies the typed payload contract.
    unsafe fn as_option(&self) -> Result<Option<&W>, NcStatus> {
        match self.tag {
            OPTION_NONE_TAG => Ok(None),
            // SAFETY: the caller supplies an initialized present payload.
            OPTION_SOME_TAG => Ok(Some(unsafe { &self.payload.some })),
            _ => Err(NC_E_INVALID_TAG),
        }
    }
}
// SAFETY: the optional tag is inspected before the recursively checked payload.
unsafe impl<T: ComValue> ComValue for ComOption<T> {
    // repr(C, i64) fixes the discriminants and the tag-plus-union layout, with
    // the present field at the start of the union. The raw unit byte can make
    // the total sizes differ, so prove the closed stride and payload offset.
    const BORROW_MATCHED_ABI_REPR: bool = T::BORROW_MATCHED_ABI_REPR
        && same_size_and_alignment::<Self, Self::AbiRepr>()
        && core::mem::offset_of!(ValueOption<T::AbiRepr>, payload) == core::mem::size_of::<i64>().next_multiple_of(core::mem::align_of::<T>());
    const MAX_COST: Option<ValueCost> = ValueCost::aggregate(&[T::MAX_COST]);
    type AbiRepr = ValueOption<T::AbiRepr>;
    type KeepAlive = Option<T::KeepAlive>;
    fn encode_value(&self, budget: &mut ValueBudget) -> Result<(Self::AbiRepr, Self::KeepAlive), NcStatus> {
        budget.value(|budget| match self {
            Self::None => Ok((ValueOption::from_option(None), None)),
            Self::Some(value) => {
                let (wire, storage) = value.encode_value(budget)?;
                Ok((ValueOption::from_option(Some(wire)), Some(storage)))
            }
        })
    }
    unsafe fn decode_value(wire: &Self::AbiRepr, budget: &mut ValueBudget) -> Result<Self, NcStatus> {
        budget.value(|budget| {
            unsafe { wire.as_option() }?
                .map(|payload| unsafe { T::decode_value(payload, budget) })
                .transpose()
                .map(Into::into)
        })
    }
    /// Converts the selected optional payload after the complete bound was checked.
    unsafe fn encode_prechecked(&self) -> Result<(Self::AbiRepr, Self::KeepAlive), NcStatus> {
        match self {
            Self::None => Ok((ValueOption::from_option(None), None)),
            Self::Some(value) => {
                // SAFETY: the enclosing bound includes the present child's maximum cost.
                let (wire, storage) = unsafe { value.encode_prechecked() }?;
                Ok((ValueOption::from_option(Some(wire)), Some(storage)))
            }
        }
    }
    /// Validates presence before inspecting the prechecked optional payload.
    unsafe fn decode_prechecked(wire: &Self::AbiRepr) -> Result<Self, NcStatus> {
        unsafe { wire.as_option() }?
            .map(|payload| unsafe { T::decode_prechecked(payload) })
            .transpose()
            .map(Into::into)
    }
}

// SAFETY: the optional wire is self-contained when the present field is.
unsafe impl<T: ComInlineValue> ComInlineValue for ComOption<T> {
    unsafe fn validate_prechecked(wire: &Self::AbiRepr) -> Result<(), NcStatus> {
        // SAFETY: as_option validates the tag before accessing the prepaid child.
        if let Some(value) = unsafe { wire.as_option() }? {
            unsafe { T::validate_prechecked(value) }?;
        }
        Ok(())
    }
}

/// Raw payload of a [`ComResult`] represented as an ordinary ABI enum.
#[repr(C)]
#[derive(Clone, Copy)]
pub union ValueResultPayload<T: Copy, E: Copy> {
    /// The initialized field when the containing enum has tag zero.
    pub ok: T,
    /// The initialized field when the containing enum has tag one.
    pub err: E,
    /// Only the error field is initialized when that case is active.
    #[doc(hidden)]
    pub inactive_ok: MaybeUninit<T>,
    /// Only the success field is initialized when that case is active.
    #[doc(hidden)]
    pub inactive_err: MaybeUninit<E>,
}

/// Raw ABI record for a [`ComResult`]. The tag and active payload are data.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueResult<T: Copy, E: Copy> {
    /// Zero selects `Ok` and one selects `Err`.
    pub tag: i64,
    /// Only the field selected by the tag must be initialized.
    pub payload: ValueResultPayload<T, E>,
}

impl<T: Copy, E: Copy> ValueResult<T, E> {
    /// Select the active payload once for both decoding and in-place validation.
    ///
    /// # Safety
    /// The selected raw field must be initialized. Invalid tags need no payload.
    unsafe fn active(&self) -> Result<ComResult<&T, &E>, NcStatus> {
        match self.tag {
            // SAFETY: each recognized tag selects its own initialized field.
            RESULT_OK_TAG => Ok(ComResult::Ok(unsafe { &self.payload.ok })),
            RESULT_ERR_TAG => Ok(ComResult::Err(unsafe { &self.payload.err })),
            _ => Err(NC_E_INVALID_TAG),
        }
    }
}

// SAFETY: the tag is checked before interpreting either payload, and each
// selected arm uses its own checked converter and retains any needed storage.
unsafe impl<T: ComValue, E: ComValue> ComValue for ComResult<T, E> {
    // repr(C, i64) places each case field at the union's start. The union
    // aligns to the stricter payload, and both declared tags match the raw record.
    const BORROW_MATCHED_ABI_REPR: bool = {
        let ok_alignment = core::mem::align_of::<T>();
        let err_alignment = core::mem::align_of::<E>();
        let payload_alignment = if ok_alignment >= err_alignment { ok_alignment } else { err_alignment };
        T::BORROW_MATCHED_ABI_REPR
            && E::BORROW_MATCHED_ABI_REPR
            && same_size_and_alignment::<Self, Self::AbiRepr>()
            && core::mem::offset_of!(ValueResult<T::AbiRepr, E::AbiRepr>, payload) == core::mem::size_of::<i64>().next_multiple_of(payload_alignment)
    };
    const FIXED_COST: Option<ValueCost> = ValueCost::alternatives(&[ValueCost::aggregate(&[T::FIXED_COST]), ValueCost::aggregate(&[E::FIXED_COST])]);
    const MAX_COST: Option<ValueCost> = ValueCost::maximum(&[ValueCost::aggregate(&[T::MAX_COST]), ValueCost::aggregate(&[E::MAX_COST])]);
    type AbiRepr = ValueResult<T::AbiRepr, E::AbiRepr>;
    type KeepAlive = Result<T::KeepAlive, E::KeepAlive>;

    fn encode_value(&self, budget: &mut ValueBudget) -> Result<(Self::AbiRepr, Self::KeepAlive), NcStatus> {
        budget.value(|budget| match self {
            Self::Ok(value) => {
                let (ok, storage) = value.encode_value(budget)?;
                Ok((
                    ValueResult {
                        tag: RESULT_OK_TAG,
                        payload: ValueResultPayload { ok },
                    },
                    Ok(storage),
                ))
            }
            Self::Err(error) => {
                let (err, storage) = error.encode_value(budget)?;
                Ok((
                    ValueResult {
                        tag: RESULT_ERR_TAG,
                        payload: ValueResultPayload { err },
                    },
                    Err(storage),
                ))
            }
        })
    }

    unsafe fn decode_value(wire: &Self::AbiRepr, budget: &mut ValueBudget) -> Result<Self, NcStatus> {
        budget.value(|budget| {
            // SAFETY: only the active payload is live under the wire contract.
            match unsafe { wire.active() }? {
                ComResult::Ok(value) => unsafe { T::decode_value(value, budget) }.map(Self::Ok),
                ComResult::Err(error) => unsafe { E::decode_value(error, budget) }.map(Self::Err),
            }
        })
    }

    unsafe fn encode_prechecked(&self) -> Result<(Self::AbiRepr, Self::KeepAlive), NcStatus> {
        match self {
            Self::Ok(value) => {
                // SAFETY: the enclosing bound includes this payload's maximum cost.
                let (ok, storage) = unsafe { value.encode_prechecked() }?;
                Ok((
                    ValueResult {
                        tag: RESULT_OK_TAG,
                        payload: ValueResultPayload { ok },
                    },
                    Ok(storage),
                ))
            }
            Self::Err(error) => {
                // SAFETY: the enclosing bound includes this payload's maximum cost.
                let (err, storage) = unsafe { error.encode_prechecked() }?;
                Ok((
                    ValueResult {
                        tag: RESULT_ERR_TAG,
                        payload: ValueResultPayload { err },
                    },
                    Err(storage),
                ))
            }
        }
    }

    unsafe fn decode_prechecked(wire: &Self::AbiRepr) -> Result<Self, NcStatus> {
        // SAFETY: the selected field is initialized and its cost has been admitted.
        match unsafe { wire.active() }? {
            ComResult::Ok(value) => unsafe { T::decode_prechecked(value) }.map(Self::Ok),
            ComResult::Err(error) => unsafe { E::decode_prechecked(error) }.map(Self::Err),
        }
    }
}

// SAFETY: neither inline alternative can reference any source storage.
unsafe impl<T: ComInlineValue, E: ComInlineValue> ComInlineValue for ComResult<T, E> {
    unsafe fn validate_prechecked(wire: &Self::AbiRepr) -> Result<(), NcStatus> {
        // SAFETY: only the tag-selected field is inspected, within the prepaid cost.
        match unsafe { wire.active() }? {
            ComResult::Ok(value) => unsafe { T::validate_prechecked(value) },
            ComResult::Err(error) => unsafe { E::validate_prechecked(error) },
        }
    }
}

/// C-layout wrapper keeps arrays out of native Rust by-value array ABI positions.
#[repr(C)]
#[derive(Clone, Copy)]
pub struct ValueArray<W: Copy, const N: usize> {
    /// Ordered raw elements, each recursively validated before acquisition.
    pub elements: [W; N],
}
// SAFETY: every array element uses its declared checked raw representation.
unsafe impl<T: ComValue, const N: usize> ComValue for [T; N] {
    // The repr(C) wrapper contains exactly the element array at offset zero.
    const BORROW_ABI_REPR: bool = T::BORROW_ABI_REPR && same_size_and_alignment::<Self, Self::AbiRepr>();
    const BORROW_MATCHED_ABI_REPR: bool = T::BORROW_MATCHED_ABI_REPR && same_size_and_alignment::<Self, Self::AbiRepr>();
    const FIXED_COST: Option<ValueCost> = ValueCost::array(T::FIXED_COST, N);
    const MAX_COST: Option<ValueCost> = ValueCost::array(T::MAX_COST, N);
    type AbiRepr = ValueArray<T::AbiRepr, N>;
    type KeepAlive = [T::KeepAlive; N];
    /// Preflights a fixed array once or shares dynamic accounting with its children.
    fn encode_value(&self, budget: &mut ValueBudget) -> Result<(Self::AbiRepr, Self::KeepAlive), NcStatus> {
        match Self::FIXED_COST {
            Some(cost) => {
                budget.fixed(cost)?;
                // SAFETY: every element's exact fixed cost is included above.
                unsafe { Self::encode_prechecked(self) }
            }
            None => budget.value(|budget| encode_array(self, |value| value.encode_value(budget))),
        }
    }
    /// Active raw elements remain checked in both accounting modes.
    unsafe fn decode_value(wire: &Self::AbiRepr, budget: &mut ValueBudget) -> Result<Self, NcStatus> {
        match Self::FIXED_COST {
            Some(cost) => {
                budget.fixed(cost)?;
                // SAFETY: raw element memory is valid and their exact cost is paid.
                unsafe { Self::decode_prechecked(wire) }
            }
            None => budget.value(|budget| decode_array(wire, |raw| unsafe { T::decode_value(raw, budget) })),
        }
    }
    /// Converts each statically accounted child without double charging it.
    unsafe fn encode_prechecked(&self) -> Result<(Self::AbiRepr, Self::KeepAlive), NcStatus> {
        encode_array(self, |value| unsafe { T::encode_prechecked(value) })
    }
    /// Validates each statically accounted child before assembling application storage.
    unsafe fn decode_prechecked(wire: &Self::AbiRepr) -> Result<Self, NcStatus> {
        decode_array(wire, |raw| unsafe { T::decode_prechecked(raw) })
    }
}

/// An array's wire and lifetime storage come from its one ComValue contract.
type EncodedArray<T, const N: usize> = (<[T; N] as ComValue>::AbiRepr, <[T; N] as ComValue>::KeepAlive);

/// Keeps independent wire/storage layouts and guards only the owning storage prefix.
fn encode_array<T: ComValue, const N: usize>(
    values: &[T; N],
    mut convert: impl FnMut(&T) -> Result<(T::AbiRepr, T::KeepAlive), NcStatus>,
) -> Result<EncodedArray<T, N>, NcStatus> {
    let mut wires = core::mem::MaybeUninit::<[T::AbiRepr; N]>::uninit();
    let pointer = wires.as_mut_ptr().cast::<T::AbiRepr>();
    let storage = crate::array::try_from_fn::<_, N>(|index| {
        let (wire, storage) = convert(&values[index])?;
        // SAFETY: the initializer calls each index in 0..N once. Wire is Copy
        // with no drop glue; partial slots are never published on failure.
        unsafe { pointer.add(index).write(wire) };
        // The initializer immediately writes/counts this owner. No fallible/user
        // work separates this wire write from its Storage ownership commit.
        Ok(storage)
    })?;
    // SAFETY: every successful Storage insertion followed its initialized wire
    // slot; success proves all N wires exist. Only Storage required cleanup.
    let elements = unsafe { wires.assume_init() };
    Ok((ValueArray { elements }, storage))
}

/// Acquires an array transactionally without leaking an already-decoded prefix.
fn decode_array<T: ComValue, const N: usize>(
    wire: &ValueArray<T::AbiRepr, N>,
    mut convert: impl FnMut(&T::AbiRepr) -> Result<T, NcStatus>,
) -> Result<[T; N], NcStatus> {
    crate::array::try_from_fn(|index| convert(&wire.elements[index]))
}

/// A raw sequence points to wire elements rather than application Rust values.
#[repr(C)]
pub struct ValueSlice<W: Copy> {
    /// Live producer-owned raw elements for the duration of one call.
    pub pointer: *const W,
    /// Number of elements, validated before constructing a borrowed raw slice.
    pub len: u64,
}
impl<W: Copy> Copy for ValueSlice<W> {}
impl<W: Copy> Clone for ValueSlice<W> {
    /// Copies only the raw descriptor, not the producer's ownership.
    fn clone(&self) -> Self {
        *self
    }
}

/// Local input descriptor after converting only the count. Conversion budgets
/// can now be charged before checking the region or borrowing any elements.
pub(crate) struct NativeSlice<W> {
    /// Original wire pointer, still unchecked and possibly null.
    pointer: *const W,
    /// Element count in native units. Its byte extent still needs validation.
    len: usize,
}

impl<W> NativeSlice<W> {
    /// Rejects lengths that would truncate on this target, including 32-bit hosts.
    pub(crate) fn new(pointer: *const W, len: u64) -> Result<Self, NcStatus> {
        let len = usize::try_from(len).map_err(|_| NC_E_OUT_OF_RANGE)?;
        Ok(Self { pointer, len })
    }

    /// Bounds the slice extent. Checked imports also verify pointer shape.
    pub(crate) fn checked_len<const CHECK_POINTER: bool>(&self) -> Result<usize, NcStatus> {
        let len = self.len;
        if len == 0 {
            return Ok(0);
        }
        if CHECK_POINTER {
            if self.pointer.is_null() {
                return Err(NC_E_POINTER);
            }
            if !self.pointer.is_aligned() {
                return Err(NC_E_INVALID_ARG);
            }
        }
        if len.checked_mul(core::mem::size_of::<W>()).is_none_or(|bytes| bytes > isize::MAX as usize) {
            return Err(NC_E_OUT_OF_RANGE);
        }
        Ok(len)
    }

    /// Borrows initialized raw elements after checking their extent.
    ///
    /// # Safety
    /// Nonempty storage that passes the checks must contain initialized elements
    /// live and immutable for `'a`. Matched calls also guarantee pointer shape.
    #[cfg(feature = "alloc")]
    unsafe fn borrow_elements<'a, const CHECK_POINTER: bool>(&self) -> Result<&'a [W], NcStatus> {
        let len = self.checked_len::<CHECK_POINTER>()?;
        if len == 0 {
            return Ok(&[]);
        }
        // SAFETY: the length fits, and the caller guarantees live, aligned backing.
        Ok(unsafe { core::slice::from_raw_parts(self.pointer, len) })
    }
}

/// Retains converted sequence data for a call. The source stays borrowed separately.
/// Identity elements with an exact prepaid cost use their original region. Other
/// elements retain concrete ABI arrays and every child keep-alive until the call ends.
#[cfg(feature = "alloc")]
pub struct ValueSequenceKeepAlive<T: ComValue> {
    /// Representation is local codec infrastructure, never part of the raw ABI.
    _arrays: SequenceArrays<T>,
}

/// The two actual sequence-production strategies, selected by the codec proof.
#[cfg(feature = "alloc")]
enum SequenceArrays<T: ComValue> {
    /// Original identity elements are kept live by the enclosing source borrow.
    Borrowed,
    /// Converted elements require both contiguous raw slots and child backing.
    Converted {
        /// Contiguous wire elements addressed by the exported sequence descriptor.
        _wires: Vec<T::AbiRepr>,
        /// Keeps every converted element's indirect data live through the call.
        _children: Vec<T::KeepAlive>,
    },
}
#[cfg(feature = "alloc")]
// SAFETY: identity elements borrow the live application source under ComValue's
// source-borrow contract. Converted elements and children live in the call guard.
// Decoding validates each element before returning independently owned Vec<T>.
unsafe impl<T: ComValue> ComValue for Vec<T> {
    type AbiRepr = ValueSlice<T::AbiRepr>;
    type KeepAlive = ValueSequenceKeepAlive<T>;
    fn encode_value(&self, budget: &mut ValueBudget) -> Result<(Self::AbiRepr, Self::KeepAlive), NcStatus> {
        budget.value(|budget| {
            budget.sequence::<T::AbiRepr>(self.len())?;
            let exact = budget.exact_elements::<T>(self.len())?;
            if T::BORROW_ABI_REPR && exact {
                // SAFETY: the recursive identity proof includes size, alignment,
                // initialized bits and identity conversion. Exact prepayment is
                // required even here because later siblings share this budget.
                let wire = ValueSlice {
                    pointer: self.as_ptr().cast::<T::AbiRepr>(),
                    len: self.len() as u64,
                };
                return Ok((wire, ValueSequenceKeepAlive { _arrays: SequenceArrays::Borrowed }));
            }
            // The second allocation owns child guards as well as the wire array.
            budget.bytes(self.len().checked_mul(core::mem::size_of::<T::KeepAlive>()).ok_or(NC_E_OUT_OF_RANGE)?)?;
            let mut wires = Vec::new();
            let mut children = Vec::new();
            wires.try_reserve_exact(self.len()).map_err(|_| NC_E_OUT_OF_MEMORY)?;
            children.try_reserve_exact(self.len()).map_err(|_| NC_E_OUT_OF_MEMORY)?;
            for value in self {
                let (wire, child) = match exact {
                    // SAFETY: exact_elements prepaid this element's exact cost.
                    true => unsafe { value.encode_prechecked() },
                    false => value.encode_value(budget),
                }?;
                wires.push(wire);
                children.push(child);
            }
            let wire = ValueSlice {
                pointer: wires.as_ptr(),
                len: wires.len() as u64,
            };
            Ok((
                wire,
                ValueSequenceKeepAlive {
                    _arrays: SequenceArrays::Converted { _wires: wires, _children: children },
                },
            ))
        })
    }
    unsafe fn decode_value(wire: &Self::AbiRepr, budget: &mut ValueBudget) -> Result<Self, NcStatus> {
        budget.value(|budget| {
            let input = NativeSlice::new(wire.pointer, wire.len)?;
            budget.sequence::<T>(input.len)?;
            let fixed = budget.exact_elements::<T>(input.len)?;
            // SAFETY: The caller supplies live raw elements for the bounded region.
            let elements = unsafe { input.borrow_elements::<true>() }?;
            let mut values = Vec::new();
            values.try_reserve_exact(input.len).map_err(|_| NC_E_OUT_OF_MEMORY)?;
            for element in elements {
                // SAFETY: each element and active backing satisfy the enclosing raw contract.
                values.push(match fixed {
                    // SAFETY: elements are initialized; their fixed costs were prepaid.
                    true => unsafe { T::decode_prechecked(element) },
                    false => unsafe { T::decode_value(element, budget) },
                }?);
            }
            Ok(values)
        })
    }
}

#[cfg(feature = "alloc")]
// SAFETY: wire text is raw bytes; UTF-8 is checked before creating String.
unsafe impl ComValue for String {
    type AbiRepr = ValueSlice<u8>;
    type KeepAlive = ();
    fn encode_value(&self, budget: &mut ValueBudget) -> Result<(Self::AbiRepr, ()), NcStatus> {
        budget.value(|budget| {
            budget.bytes(self.len())?;
            Ok((
                ValueSlice {
                    pointer: self.as_ptr(),
                    len: self.len() as u64,
                },
                (),
            ))
        })
    }
    unsafe fn decode_value(wire: &Self::AbiRepr, budget: &mut ValueBudget) -> Result<Self, NcStatus> {
        budget.value(|budget| {
            let input = NativeSlice::new(wire.pointer, wire.len)?;
            budget.bytes(input.len)?;
            // SAFETY: The caller supplies live bytes and the size was preflighted.
            let text = core::str::from_utf8(unsafe { input.borrow_elements::<true>() }?).map_err(|_| NC_E_INVALID_ARG)?;
            let mut owned = String::new();
            owned.try_reserve_exact(text.len()).map_err(|_| NC_E_OUT_OF_MEMORY)?;
            owned.push_str(text);
            Ok(owned)
        })
    }
}

// SAFETY: the wire borrows the source owner's exact pair through decoding.
// An independent owner acquires one reference on the original header.
unsafe impl<T: crate::ComInterface + 'static> ComValue for crate::ComArc<T> {
    type AbiRepr = crate::NcSharedBorrow<T>;
    type KeepAlive = ();
    fn encode_value(&self, budget: &mut ValueBudget) -> Result<(Self::AbiRepr, ()), NcStatus> {
        budget.value(|_| Ok((self.as_shared_borrow(), ())))
    }
    unsafe fn decode_value(wire: &Self::AbiRepr, budget: &mut ValueBudget) -> Result<Self, NcStatus> {
        budget.value(|_| {
            // SAFETY: the borrow source keeps the original shared header live through retain.
            Ok(unsafe { wire.retain() })
        })
    }
}

// SAFETY: the wire borrows the original live weak header and exact
// interface. The decoder acquires bookkeeping without promotion.
unsafe impl<T: crate::ComInterface + 'static> ComValue for crate::ComWeak<T> {
    type AbiRepr = crate::NcSharedWeakBorrow<T>;
    type KeepAlive = ();

    fn encode_value(&self, budget: &mut ValueBudget) -> Result<(Self::AbiRepr, ()), NcStatus> {
        budget.value(|_| Ok((self.as_weak_borrow(), ())))
    }

    unsafe fn decode_value(wire: &Self::AbiRepr, budget: &mut ValueBudget) -> Result<Self, NcStatus> {
        budget.value(|_| Ok(unsafe { wire.retain() }))
    }
}

// SAFETY: array wires remain self-contained when their elements do.
unsafe impl<T: ComInlineValue, const N: usize> ComInlineValue for [T; N] {
    unsafe fn validate_prechecked(wire: &Self::AbiRepr) -> Result<(), NcStatus> {
        if !T::BORROW_ABI_REPR {
            for element in &wire.elements {
                // SAFETY: each element is initialized and prepaid by the array.
                unsafe { T::validate_prechecked(element) }?;
            }
        }
        Ok(())
    }
}

/// Converts a copied input or output using the same recursive checked codec.
/// Inline proof ensures discarded storage cannot invalidate the returned wire.
#[inline(always)]
pub fn encode_inline<T: ComInlineValue>(value: &T) -> Result<T::AbiRepr, NcStatus> {
    match T::MAX_COST {
        Some(cost) if cost.values <= MAX_VALUE_COUNT && cost.depth <= MAX_VALUE_DEPTH => {
            // SAFETY: every possible allocation-free shape fits this isolated conversion.
            unsafe { value.encode_prechecked() }.map(|(wire, _storage)| wire)
        }
        // A large bound is not grounds to reject a smaller active alternative.
        _ => value.encode_value(&mut ValueBudget::default()).map(|(wire, _storage)| wire),
    }
}
/// Acquires a copied value after validating every active field.
///
/// # Safety
/// The raw value must satisfy ComValue::decode_value's initialized-storage contract.
#[inline(always)]
pub unsafe fn decode_inline<T: ComInlineValue>(wire: &T::AbiRepr) -> Result<T, NcStatus> {
    match T::MAX_COST {
        Some(cost) if cost.values <= MAX_VALUE_COUNT && cost.depth <= MAX_VALUE_DEPTH => {
            // SAFETY: raw storage is initialized; the complete bound fits an isolated
            // conversion. This still validates the selected tag and every active field.
            unsafe { T::decode_prechecked(wire) }
        }
        // SAFETY: the caller supplies the same raw backing for ordinary accounting.
        _ => unsafe { T::decode_value(wire, &mut ValueBudget::default()) },
    }
}

/// Reserves storage for a destination whose element layout and count already
/// passed the shared buffer budget.
#[cfg(feature = "alloc")]
fn reserve_value_buffer<T>(len: usize) -> Result<Vec<T>, NcStatus> {
    let mut result = Vec::new();
    result.try_reserve_exact(len).map_err(|_| NC_E_OUT_OF_MEMORY)?;
    Ok(result)
}

/// Computes the shared conversion policy before allocation or raw element reads.
/// `Element` supplies recursive costs; `Stored` determines this direction's bytes.
#[cfg(feature = "alloc")]
fn buffer_budget<Element: ComInlineValue, Stored>(len: usize) -> Result<(ValueBudget, bool), NcStatus> {
    let mut budget = ValueBudget::default();
    budget.sequence::<Stored>(len)?;
    // This budget belongs to the complete isolated buffer, so no later sibling
    // needs its remainder. An affordable maximum may therefore replace actual
    // variant accounting here; shared Vec traversals use exact_elements only.
    let prechecked = match budget.exact_elements::<Element>(len)? {
        true => true,
        false => match Element::MAX_COST.and_then(|cost| cost.elements(len)) {
            Some(cost) if cost.values <= budget.values && cost.depth <= budget.depth => {
                budget.fixed(cost)?;
                true
            }
            _ => false,
        },
    };
    Ok((budget, prechecked))
}

/// Encodes into capacity already owned by the caller, using the shared codec loop.
/// Capacity is an internal preparation invariant; no reserve occurs in this loop.
#[cfg(feature = "alloc")]
fn encode_buffer_elements<T: ComInlineValue>(values: &[T], result: &mut Vec<T::AbiRepr>, mut budget: ValueBudget, prechecked: bool) -> Result<(), NcStatus> {
    assert!(result.capacity() >= values.len(), "output wire capacity was not prepared");
    result.clear();
    for value in values {
        result.push(
            match prechecked {
                // SAFETY: the complete fixed/maximum cost was prepaid for every element.
                true => unsafe { value.encode_prechecked() },
                false => value.encode_value(&mut budget),
            }?
            .0,
        );
    }
    Ok(())
}

/// Decodes into reserved native storage without publishing partially checked data.
/// The caller keeps the complete wire slice readable throughout this conversion.
#[cfg(feature = "alloc")]
unsafe fn decode_buffer_elements<T: ComInlineValue>(
    elements: &[T::AbiRepr],
    result: &mut Vec<T>,
    mut budget: ValueBudget,
    prechecked: bool,
) -> Result<(), NcStatus> {
    assert!(result.capacity() >= elements.len(), "output value capacity was not prepared");
    result.clear();
    for element in elements {
        result.push(match prechecked {
            // SAFETY: initialized wire elements and their prepaid recursive costs
            // satisfy the codec contract; restricted bits still require validation.
            true => unsafe { T::decode_prechecked(element) },
            false => unsafe { T::decode_value(element, &mut budget) },
        }?);
    }
    Ok(())
}

/// Encodes an initialized buffer into raw elements without assuming Rust layout.
#[cfg(feature = "alloc")]
pub fn encode_value_buffer<T: ComInlineValue>(values: &[T]) -> Result<Vec<T::AbiRepr>, NcStatus> {
    let (budget, prechecked) = buffer_budget::<T, T::AbiRepr>(values.len())?;
    let mut result = reserve_value_buffer(values.len())?;
    encode_buffer_elements(values, &mut result, budget, prechecked)?;
    Ok(result)
}

/// Validates every raw element before exposing an application buffer.
///
/// # Safety
/// A nonempty region that passes the shape checks contains `len` initialized
/// wire elements, readable for this call.
#[cfg(feature = "alloc")]
pub unsafe fn decode_value_buffer<T: ComInlineValue>(pointer: *const T::AbiRepr, len: u64) -> Result<Vec<T>, NcStatus> {
    unsafe { decode_buffer::<T, true>(pointer, len) }
}

/// Decodes an initialized buffer. Only an explicit raw importer checks pointer
/// shape. Both paths apply the resource budget before reading any element.
#[cfg(feature = "alloc")]
pub(crate) unsafe fn decode_buffer<T: ComInlineValue, const CHECK_POINTER: bool>(pointer: *const T::AbiRepr, len: u64) -> Result<Vec<T>, NcStatus> {
    let input = NativeSlice::new(pointer, len)?;
    let (budget, prechecked) = buffer_budget::<T, T>(input.len)?;
    // SAFETY: The raw producer supplies live initialized storage for this call.
    let elements = unsafe { input.borrow_elements::<CHECK_POINTER>() }?;
    let mut result = reserve_value_buffer(input.len)?;
    // SAFETY: the validated slice borrows the same live raw elements.
    unsafe { decode_buffer_elements(elements, &mut result, budget, prechecked) }?;
    Ok(result)
}

// SAFETY: unit has a concrete byte representation; only its sole value is accepted.
unsafe impl ComValue for () {
    const FIXED_COST: Option<ValueCost> = Some(ValueCost::SCALAR);
    type AbiRepr = u8;
    type KeepAlive = ();
    fn encode_value(&self, budget: &mut ValueBudget) -> Result<(u8, ()), NcStatus> {
        budget.value(|_| Ok((0, ())))
    }
    /// Counts this leaf and validates its raw byte before constructing a Rust value.
    unsafe fn decode_value(wire: &u8, budget: &mut ValueBudget) -> Result<Self, NcStatus> {
        budget.value(|_| unsafe { Self::decode_prechecked(wire) })
    }
    /// Encodes the sole active leaf after its enclosing resource check.
    unsafe fn encode_prechecked(&self) -> Result<(u8, ()), NcStatus> {
        Ok((0, ()))
    }
    /// Rejects invalid raw bytes even when no budget bookkeeping is needed.
    unsafe fn decode_prechecked(wire: &u8) -> Result<Self, NcStatus> {
        match wire {
            0 => Ok(()),
            _ => Err(NC_E_INVALID_ARG),
        }
    }
}
// SAFETY: the unit byte is self-contained.
unsafe impl ComInlineValue for () {}
