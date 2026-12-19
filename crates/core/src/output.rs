//! One-way copied output: implementation writers initialize raw slots, callers acquire results.
//!
//! Rust containers and writer layouts stay local to each library. Only an element
//! pointer, capacity, logical offset, and initialized-prefix count cross the ABI.
//! Old destination contents are never input. A valid producer or an explicit
//! raw check establishes element validity. Failed calls expose no result.

use core::{marker::PhantomData, mem::MaybeUninit};
use crate::{ComInlineValue, NcStatus, NC_E_OUT_OF_RANGE, NC_E_POINTER};
#[cfg(feature = "alloc")]
use alloc::vec::Vec;

/// Compile-time choice shared by reservation, writing and acquisition.
/// No storage discriminator is passed across the ABI.
#[derive(Clone, Copy)]
enum Storage {
    /// Every initialized bit pattern is valid. Only the prefix count needs checking.
    Direct,
    /// The layouts match, but only a valid producer or a raw check establishes validity.
    SharedRestricted,
    /// The raw and native representations require a checked conversion.
    Convert,
}

impl Storage {
    /// A matched layout alone never grants access to unchecked Rust values.
    const fn of<T: ComInlineValue>() -> Self {
        const { assert!(T::INLINE, "copied output needs an allocation-free inline codec") };
        if T::BORROW_ABI_REPR {
            Self::Direct
        } else if T::BORROW_MATCHED_ABI_REPR {
            Self::SharedRestricted
        } else {
            Self::Convert
        }
    }

    /// Valid typed elements can be copied into the same number of raw slots.
    const fn shared_layout(self) -> bool {
        matches!(self, Self::Direct | Self::SharedRestricted)
    }
}

/// Call-scoped implementation view of fresh copied output, never readable native values.
///
/// The constructor admits the whole capacity before implementation entry. A writer
/// cannot allocate, retain caller storage, read old elements, or expose a native
/// reference into raw wire slots. Dropping it does not publish the prefix: the
/// generated thunk publishes counts only after the implementation succeeds.
pub struct NcOutputWriter<'a, T: ComInlineValue> {
    /// Method-defined source offset; independent of the raw destination address.
    offset: u64,
    /// Caller-owned storage; inactive payload and padding bytes need not be initialized.
    slots: &'a mut [MaybeUninit<T::AbiRepr>],
    /// Thunk-local count, borrowed so a moved writer can report completed writes.
    written: &'a mut u64,
    /// Keeps this view invariant in its native element without owning such elements.
    native: PhantomData<T>,
}

impl<'a, T: ComInlineValue> NcOutputWriter<'a, T> {
    /// Checks output capacity and pointer shape without reading destination bytes.
    ///
    /// # Safety
    /// Nonempty storage that passes the null and alignment checks is exclusively
    /// writable for `capacity` wire elements and live for `'a`. The count is distinct.
    /// The caller must not read slots until successful count publication. Neither
    /// the elements nor their restricted fields need to be initialized on entry.
    #[doc(hidden)]
    pub unsafe fn from_raw(offset: u64, pointer: *mut T::AbiRepr, capacity: u64, written: &'a mut u64) -> Result<Self, NcStatus> {
        unsafe { Self::borrow_slots::<true>(offset, pointer, capacity, written) }
    }

    /// Borrows the destination of a matched generated method.
    ///
    /// # Safety
    /// For nonzero capacity, the pointer is aligned, non-null and exclusively
    /// writable for the requested elements. Empty storage may use null.
    /// The count is separate and valid for the duration of the call.
    #[doc(hidden)]
    pub unsafe fn from_call(offset: u64, pointer: *mut T::AbiRepr, capacity: u64, written: &'a mut u64) -> Result<Self, NcStatus> {
        unsafe { Self::borrow_slots::<false>(offset, pointer, capacity, written) }
    }

    /// Capacity bounds apply to every caller. Raw imports also check pointer shape.
    unsafe fn borrow_slots<const CHECK_POINTER: bool>(offset: u64, pointer: *mut T::AbiRepr, capacity: u64, written: &'a mut u64) -> Result<Self, NcStatus> {
        let count = usize::try_from(capacity).map_err(|_| NC_E_OUT_OF_RANGE)?;
        // Only the caller materializes a native result. This writer borrows
        // exactly the wire slots, including when forwarding the whole region.
        crate::value::check_extent::<T::AbiRepr>(count)?;
        let pointer = match count {
            0 => core::ptr::NonNull::<MaybeUninit<T::AbiRepr>>::dangling().as_ptr(),
            _ if CHECK_POINTER && (pointer.is_null() || !pointer.is_aligned()) => return Err(NC_E_POINTER),
            _ => pointer.cast(),
        };
        *written = 0;
        // SAFETY: the caller supplies the exclusive region for the checked capacity.
        // MaybeUninit permits borrowing slots before their first write.
        let slots = unsafe { core::slice::from_raw_parts_mut(pointer, count) };
        Ok(Self {
            offset,
            slots,
            written,
            native: PhantomData,
        })
    }

    /// Returns the source offset interpreted by the particular getter.
    pub fn offset(&self) -> u64 {
        self.offset
    }
    /// Returns the number of available result slots, including already written ones.
    pub fn capacity(&self) -> usize {
        self.slots.len()
    }
    /// Returns the initialized prefix length; this count is not yet ABI publication.
    pub fn written(&self) -> usize {
        *self.written as usize
    }
    /// Returns the remaining slots available for additional writes.
    pub fn remaining(&self) -> usize {
        self.capacity() - self.written()
    }
    /// Returns true when the getter was supplied no output capacity.
    pub fn is_empty(&self) -> bool {
        self.capacity() == 0
    }

    /// Provides this untouched destination to another synchronous COM implementation.
    /// Forwarding uses the same raw slots without scratch allocation. The inner
    /// caller bounds its reported count before updating this thunk's count.
    /// A partially filled writer cannot be forwarded as a fresh whole output.
    pub fn forward(self) -> Result<NcOutput<'a, T>, NcStatus> {
        match *self.written {
            0 => {
                let capacity = self.slots.len();
                Ok(NcOutput {
                    target: OutputTarget::Forward { slots: self.slots, count: self.written },
                    offset: self.offset,
                    capacity,
                })
            }
            _ => Err(crate::NC_E_INVALID_ARG),
        }
    }

    /// Encodes one native value directly into its next raw destination slot.
    pub fn push(&mut self, value: T) -> Result<(), NcStatus> {
        self.extend_from_slice(core::slice::from_ref(&value))
    }

    /// Keep the potentially large encoded temporary out of the stack frame
    /// used by a bulk copy, including in unoptimized builds.
    #[inline(never)]
    fn encode_converted(&mut self, values: &[T]) -> Result<(), NcStatus> {
        for value in values {
            let wire = crate::encode_inline(value)?;
            let index = self.written();
            self.slots[index].write(wire);
            *self.written += 1;
        }
        Ok(())
    }

    /// Appends a native slice, retaining bulk-copy speed for wire-identical types.
    /// Insufficient space is rejected before any element from this slice is written.
    pub fn extend_from_slice(&mut self, values: &[T]) -> Result<(), NcStatus> {
        if values.len() > self.remaining() {
            return Err(NC_E_OUT_OF_RANGE);
        }
        match Storage::of::<T>().shared_layout() {
            true => {
                // SAFETY: the typed source supplies valid active fields in the
                // exact raw layout. The disjoint destination has enough slots.
                // A buffer copy preserves uninitialized padding and inactive bytes.
                unsafe {
                    core::ptr::copy_nonoverlapping(
                        values.as_ptr().cast::<T::AbiRepr>(),
                        self.slots.as_mut_ptr().add(self.written()).cast(),
                        values.len(),
                    );
                }
                *self.written += values.len() as u64;
                Ok(())
            }
            false => self.encode_converted(values),
        }
    }
}

/// Caller-owned copied results with reusable native and, when needed, wire capacity.
///
/// Layout-compatible results use a single allocation, including restricted
/// elements. Other results retain separate raw capacity for conversion.
/// Acquiring an output view immediately discards previous results,
/// including when the view is abandoned or an earlier argument rejects before
/// preparation. Applications requiring old/new rollback keep a separate snapshot.
#[cfg(feature = "alloc")]
pub struct NcOutputBuffer<T: ComInlineValue> {
    /// Only fully acquired, published native results may be observed through this field.
    values: Vec<T>,
    /// Converted slots have capacity but no readable element length outside a call.
    wires: Vec<T::AbiRepr>,
}

#[cfg(feature = "alloc")]
impl<T: ComInlineValue> NcOutputBuffer<T> {
    /// Creates an empty result buffer without allocating.
    pub fn new() -> Self {
        Self { values: Vec::new(), wires: Vec::new() }
    }
    /// Reuses an application's native allocation while discarding its old values.
    pub fn from_vec(mut values: Vec<T>) -> Self {
        values.clear();
        Self { values, wires: Vec::new() }
    }
    /// Move the decoding temporary to a separate stack frame. A branch in
    /// acquisition would otherwise reserve space for T even when sharing
    /// storage for a large fixed array in an unoptimized build.
    ///
    /// # Safety
    /// Both vectors have capacity for count elements and zero length. The
    /// admitted raw prefix contains initialized active fields.
    #[inline(never)]
    unsafe fn decode_converted(&mut self, count: usize) -> Result<(), NcStatus> {
        let native = &mut self.values.spare_capacity_mut()[..count];
        let wires = &self.wires.spare_capacity_mut()[..count];
        for (slot, wire) in native.iter_mut().zip(wires) {
            // SAFETY: keep the decoded prefix private until grouped publication.
            let wire = unsafe { wire.assume_init_ref() };
            slot.write(unsafe { crate::decode_inline::<T>(wire) }?);
        }
        Ok(())
    }

    /// Borrows only the results of a completely successful call.
    pub fn as_slice(&self) -> &[T] {
        &self.values
    }
    /// Returns the number of published native results.
    pub fn len(&self) -> usize {
        self.values.len()
    }
    /// Returns retained native capacity; a call still uses its explicit requested capacity.
    /// Converted wire storage may have a separately rounded allocation.
    pub fn capacity(&self) -> usize {
        self.values.capacity()
    }
    /// Returns true when there are no published results.
    pub fn is_empty(&self) -> bool {
        self.values.is_empty()
    }
    /// Discards published results without releasing reusable capacity.
    pub fn clear(&mut self) {
        self.values.clear();
    }
    /// Transfers the native results; any separate wire capacity is released locally.
    pub fn into_vec(self) -> Vec<T> {
        self.values
    }
    /// Borrows this buffer for one getter with explicit source offset and capacity.
    /// Immediately discards previous results while retaining both allocations,
    /// even if this view is never prepared or the generated call fails earlier.
    /// Pass this view to a fallible method or call [NcOutput::prepare] for a
    /// plain method. Constructing this view requires no allocation.
    pub fn output(&mut self, offset: u64, capacity: usize) -> NcOutput<'_, T> {
        self.values.clear();
        NcOutput {
            target: OutputTarget::Buffer(self),
            offset,
            capacity,
        }
    }
}

#[cfg(feature = "alloc")]
impl<T: ComInlineValue> Default for NcOutputBuffer<T> {
    /// Default buffers have no allocation or published results.
    fn default() -> Self {
        Self::new()
    }
}

#[cfg(feature = "alloc")]
impl<T: ComInlineValue> core::ops::Deref for NcOutputBuffer<T> {
    /// Read-only access never exposes raw slots or an incomplete native acquisition.
    type Target = [T];
    /// Provides the published slice using ordinary collection operations.
    fn deref(&self) -> &[T] {
        self.as_slice()
    }
}

/// Exclusive call argument for one output-only getter; no Rust layout crosses COM.
///
/// Acquiring this view clears the destination's previous published results, even
/// if the view is abandoned or another argument fails before this one prepares.
/// Preparation checks extents and reserves storage before implementation entry.
/// Only successful acquisition of every output publishes the new initialized
/// prefixes. Failure or abandonment leaves no published result; reusable caller
/// allocations remain caller-owned.
pub struct NcOutput<'a, T: ComInlineValue> {
    /// Keeps caller storage exclusively borrowed through acquisition and publication.
    target: OutputTarget<'a, T>,
    /// Logical source offset passed unchanged to the implementation.
    offset: u64,
    /// Requested slots, independent of the allocator's possibly larger capacity.
    capacity: usize,
}

/// Caller storage alternatives share one output-only protocol, without erased types.
enum OutputTarget<'a, T: ComInlineValue> {
    /// Reusable allocation-backed results, including restricted native/wire conversion.
    #[cfg(feature = "alloc")]
    Buffer(&'a mut NcOutputBuffer<T>),
    /// Allocation-free slots with a matching layout, checked before count publication.
    Direct {
        /// Caller retains uninitialized storage; no native slice is manufactured.
        slots: &'a mut [MaybeUninit<T>],
        /// Published result length, kept at zero until complete call success.
        count: &'a mut usize,
    },
    /// Forwarding to another implementation reborrows the admitted wire slots and uses a local count.
    Forward {
        /// No old contents are read; the nested call produces a fresh prefix.
        slots: &'a mut [MaybeUninit<T::AbiRepr>],
        /// Outer thunk's private count, published only when the inner call completes.
        count: &'a mut u64,
    },
}

/// A plain method's caller supplies this reserved destination. The raw storage
/// and private count are valid for one synchronous ABI call.
///
/// Only a successfully acquired output can publish its prefix.
///
/// ```compile_fail,E0599
/// use neocogi_com::PreparedOutput;
/// fn publish_before_conversion(output: PreparedOutput<'_, u32>) { output.publish(); }
/// ```
///
/// ```compile_fail,E0382
/// use neocogi_com::PreparedOutput;
/// unsafe fn convert_twice(output: PreparedOutput<'_, u32>) {
///     let _first = unsafe { output.convert_output() };
///     let _second = unsafe { output.convert_output() };
/// }
/// ```
pub struct PreparedOutput<'a, T: ComInlineValue> {
    /// Exclusive destination, still visibly empty.
    output: NcOutput<'a, T>,
    /// Implementation-reported prefix, checked before reading the wire.
    written: u64,
}

/// A valid prefix awaiting successful acquisition of its sibling outputs.
/// Dropping or forgetting this guard leaves the destination's length at zero.
#[doc(hidden)]
pub struct AcquiredOutput<'a, T: ComInlineValue> {
    /// Retains exclusive access to the initialized prefix until publication.
    target: OutputTarget<'a, T>,
    /// Checked number of native elements ready for publication.
    count: usize,
}

impl<'a, T: ComInlineValue> NcOutput<'a, T> {
    /// Borrows allocation-free slots with a proven matching layout. Explicit
    /// raw imports validate restricted fields in place. A layout that
    /// needs conversion returns `NC_E_INVALID_ARG` without taking the slots.
    /// The supplied count publishes only after the whole generated call succeeds.
    pub fn from_slots(offset: u64, slots: &'a mut [MaybeUninit<T>], count: &'a mut usize) -> Result<Self, NcStatus> {
        match Storage::of::<T>().shared_layout() {
            false => Err(crate::NC_E_INVALID_ARG),
            true => {
                *count = 0;
                let capacity = slots.len();
                Ok(Self {
                    target: OutputTarget::Direct { slots, count },
                    offset,
                    capacity,
                })
            }
        }
    }
    /// Reserves all storage for a plain call before moving any input owner.
    /// Fallible methods perform this step in their generated caller. Forwarded
    /// and caller-provided slots need no allocation. A failure leaves this
    /// destination empty, including when it previously contained published data.
    pub fn prepare(mut self) -> Result<PreparedOutput<'a, T>, NcStatus> {
        if !matches!(&self.target, OutputTarget::Forward { .. }) {
            crate::value::check_output_capacity::<T>(self.capacity)?;
        }
        match &mut self.target {
            #[cfg(feature = "alloc")]
            OutputTarget::Buffer(buffer) => {
                // Native length is zero; reserve keeps earlier reusable capacity.
                buffer.values.try_reserve_exact(self.capacity).map_err(|_| crate::NC_E_OUT_OF_MEMORY)?;
                if !Storage::of::<T>().shared_layout() {
                    buffer.wires.try_reserve_exact(self.capacity).map_err(|_| crate::NC_E_OUT_OF_MEMORY)?;
                }
            }
            OutputTarget::Direct { .. } | OutputTarget::Forward { .. } => {}
        }
        Ok(PreparedOutput { output: self, written: 0 })
    }
}

impl<'a, T: ComInlineValue> PreparedOutput<'a, T> {
    /// Preserves the getter's logical source offset.
    pub fn offset(&self) -> u64 {
        self.output.offset
    }
    /// Returns the requested ABI capacity, never the allocator's rounded capacity.
    pub fn capacity(&self) -> u64 {
        self.output.capacity as u64
    }
    /// Borrows raw output storage without creating initialized native elements.
    pub fn as_mut_ptr(&mut self) -> *mut T::AbiRepr {
        match &mut self.output.target {
            #[cfg(feature = "alloc")]
            OutputTarget::Buffer(buffer) => match Storage::of::<T>().shared_layout() {
                true => buffer.values.as_mut_ptr().cast(),
                false => buffer.wires.as_mut_ptr().cast(),
            },
            OutputTarget::Direct { slots, .. } => slots.as_mut_ptr().cast(),
            OutputTarget::Forward { slots, .. } => slots.as_mut_ptr().cast(),
        }
    }
    /// Supplies the independent prefix-count slot to the synchronous raw call.
    pub fn written_ptr(&mut self) -> *mut u64 {
        &mut self.written
    }
    /// Acquires an explicit raw proposal, checking restricted fields in place
    /// or decoding them into reserved native storage. This also checks raw
    /// forwarded slots before their count can reach an outer writer.
    /// `checkPrefix_ok_iff` in `proof/ComProof/Output.lean` models the
    /// count bound and the checks on the reported prefix.
    ///
    /// # Safety
    /// Call after implementation success with valid storage. A fitting reported
    /// count requires an initialized active prefix. The codec checks restricted
    /// contents before constructing native values.
    pub unsafe fn convert_output(self) -> Result<AcquiredOutput<'a, T>, NcStatus> {
        // SAFETY: the caller supplies initialized raw fields. Check their contents.
        unsafe { self.acquire::<true>() }
    }

    /// Acquires output from a matched call. Shared layouts and forwarded
    /// storage need only a count check. Other layouts decode at the final
    /// native destination. Publication remains a separate step.
    ///
    /// # Safety
    /// Call only after success that delivers the outputs. For a fitting
    /// reported count, the producer must have initialized every active field
    /// of the prefix with valid values of its declared type, including boolean
    /// bytes and discriminants. A matching signature alone cannot prove this.
    /// Use [`Self::convert_output`] for initialized, unchecked raw proposals.
    pub unsafe fn acquire_from_call(self) -> Result<AcquiredOutput<'a, T>, NcStatus> {
        // SAFETY: the producer guarantees valid active fields for a fitting prefix.
        unsafe { self.acquire::<false>() }
    }

    /// Bounds the count before any storage access. Only explicit raw imports
    /// need an element walk in the absence of a representation conversion.
    ///
    /// # Safety
    /// A fitting prefix has initialized active fields. When CHECK_RAW is false
    /// the fields must also be producer-valid under the declared ABI.
    unsafe fn acquire<const CHECK_RAW: bool>(mut self) -> Result<AcquiredOutput<'a, T>, NcStatus> {
        let count = usize::try_from(self.written).map_err(|_| NC_E_OUT_OF_RANGE)?;
        if count > self.output.capacity {
            return Err(NC_E_OUT_OF_RANGE);
        }
        match (Storage::of::<T>(), &mut self.output.target) {
            (Storage::Direct, _) => {}
            #[cfg(feature = "alloc")]
            (Storage::Convert, OutputTarget::Buffer(buffer)) => {
                // SAFETY: count fits both reservations and the active wire
                // fields have been initialized by the successful implementation.
                unsafe { buffer.decode_converted(count) }?;
            }
            // The outer caller owns any eventual conversion of forwarded slots.
            (Storage::SharedRestricted, _) | (Storage::Convert, OutputTarget::Forward { .. }) => {
                if CHECK_RAW {
                    let pointer = self.as_mut_ptr();
                    for index in 0..count {
                        // SAFETY: the bounded prefix has initialized active fields.
                        // Validation borrows only raw storage until it succeeds.
                        unsafe { T::validate_prechecked(&*pointer.add(index)) }?;
                    }
                }
            }
            (Storage::Convert, OutputTarget::Direct { .. }) => unreachable!("from_slots requires matching layouts"),
        }
        Ok(AcquiredOutput { target: self.output.target, count })
    }
}

impl<T: ComInlineValue> AcquiredOutput<'_, T> {
    /// Exposes the acquired prefix. Generated callers first acquire every output.
    pub fn publish(self) {
        match self.target {
            #[cfg(feature = "alloc")]
            OutputTarget::Buffer(buffer) => {
                // SAFETY: the bounded prefix is decoded, checked in place, or
                // supplied by a valid producer with a proven shared layout.
                unsafe { buffer.values.set_len(self.count) };
            }
            OutputTarget::Direct { count, .. } => *count = self.count,
            OutputTarget::Forward { count, .. } => *count = self.count as u64,
        }
    }
}

#[cfg(test)]
mod tests {
    //! Stack output proves the exact protocol also works with alloc disabled.
    use super::*;

    /// Contrast the two entry points on identical valid bytes. The counter
    /// observes both decoding and the default scalar validator.
    #[test]
    fn matched_acquisition_skips_restricted_elements() {
        use crate::{ComValue, ValueBudget, ValueCost};
        use core::sync::atomic::{AtomicUsize, Ordering::Relaxed};

        static VISITS: AtomicUsize = AtomicUsize::new(0);
        /// A boolean whose codec records every inspection of a wire byte.
        #[repr(transparent)]
        #[derive(Clone, Copy)]
        struct Flag(bool);

        // SAFETY: transparent storage and all conversions use the bool contract.
        unsafe impl ComValue for Flag {
            const INFALLIBLE_INLINE: bool = true;
            const BORROW_MATCHED_ABI_REPR: bool = bool::BORROW_MATCHED_ABI_REPR;
            const FIXED_COST: Option<ValueCost> = bool::FIXED_COST;
            type AbiRepr = u8;
            type KeepAlive = ();
            fn encode_value(&self, budget: &mut ValueBudget) -> Result<(u8, ()), NcStatus> {
                self.0.encode_value(budget)
            }
            unsafe fn decode_value(wire: &u8, budget: &mut ValueBudget) -> Result<Self, NcStatus> {
                budget.value(|_| unsafe { Self::decode_prechecked(wire) })
            }
            unsafe fn encode_prechecked(&self) -> Result<(u8, ()), NcStatus> {
                unsafe { self.0.encode_prechecked() }
            }
            unsafe fn decode_prechecked(wire: &u8) -> Result<Self, NcStatus> {
                VISITS.fetch_add(1, Relaxed);
                unsafe { bool::decode_prechecked(wire) }.map(Self)
            }
        }
        // SAFETY: a boolean owns no resources and its wire is self-contained.
        unsafe impl ComInlineValue for Flag {}

        /// Supply a valid two-element prefix with unused tail capacity.
        fn complete(output: NcOutput<'_, Flag>, matched: bool) {
            let mut prepared = output.prepare().unwrap();
            // SAFETY: all three destinations have space for these two valid
            // boolean bytes. Both entry points consume the preparation once.
            unsafe {
                prepared.as_mut_ptr().write(1);
                prepared.as_mut_ptr().add(1).write(0);
                *prepared.written_ptr() = 2;
                let result = if matched { prepared.acquire_from_call() } else { prepared.convert_output() };
                result.unwrap().publish();
            }
            assert_eq!(VISITS.swap(0, Relaxed), if matched { 0 } else { 2 });
        }

        for matched in [true, false] {
            let mut slots = [MaybeUninit::<Flag>::uninit(); 3];
            let mut count = 0;
            complete(NcOutput::from_slots(0, &mut slots, &mut count).unwrap(), matched);
            assert_eq!(count, 2);
            // SAFETY: the published prefix contains two valid flags.
            assert!(unsafe { slots[0].assume_init() }.0);
            let mut raw = [0u8; 3];
            let mut written = 0;
            // SAFETY: raw provides three exclusive byte slots and a separate count.
            let writer = unsafe { NcOutputWriter::<Flag>::from_call(0, raw.as_mut_ptr(), 3, &mut written) }.unwrap();
            complete(writer.forward().unwrap(), matched);
            assert_eq!(written, 2);
            #[cfg(feature = "alloc")]
            {
                let mut buffer = NcOutputBuffer::<Flag>::new();
                complete(buffer.output(0, 3), matched);
                assert_eq!(buffer.len(), 2);
            }
        }
    }

    /// An absent option leaves even a wide, aligned payload entirely unused.
    #[test]
    fn absent_stack_output_only_requires_the_option_tag() {
        use crate::{ComOption, ValueOptionPayload};
        use core::mem::{align_of, size_of};
        type Payload = [u64; 2];
        type Item = ComOption<Payload>;
        const {
            assert!(size_of::<ValueOptionPayload<Payload>>() == size_of::<Payload>());
            assert!(align_of::<ValueOptionPayload<Payload>>() == align_of::<Payload>());
        }
        let mut slots = [MaybeUninit::<Item>::uninit()];
        let mut count = 0;
        let mut prepared = NcOutput::from_slots(0, &mut slots, &mut count).unwrap().prepare().unwrap();
        // SAFETY: tag zero selects None. No payload byte is initialized or read.
        unsafe {
            (&raw mut (*prepared.as_mut_ptr()).tag).write(0);
            *prepared.written_ptr() = 1;
            prepared.convert_output().unwrap().publish();
        }
        assert_eq!(count, 1);
        // SAFETY: the only active field in this published element is its tag.
        assert_eq!(unsafe { slots[0].assume_init() }, ComOption::None);
    }

    /// Nested restricted elements can be checked without allocator support.
    #[test]
    fn stack_results_check_active_fields_before_publishing() {
        use crate::{ComOption, ComResult, NC_E_INVALID_ARG, NC_E_INVALID_TAG, encode_inline};
        type Item = ComResult<ComOption<[bool; 2]>, bool>;
        let mut slots = [MaybeUninit::<Item>::uninit()];
        let mut count = 0;
        for (tag, byte, status) in [
            (0, 1, Ok(())),
            (0, 2, Err(NC_E_INVALID_ARG)),
            (1, 3, Err(NC_E_INVALID_ARG)),
            (2, 0, Err(NC_E_INVALID_TAG)),
        ] {
            let mut prepared = NcOutput::from_slots(0, &mut slots, &mut count).unwrap().prepare().unwrap();
            let mut raw = if tag == 0 {
                let mut inner = encode_inline(&ComOption::Some([true, false])).unwrap();
                // SAFETY: the encoder initialized the active Some array.
                unsafe { inner.payload.some.elements[1] = byte };
                crate::ValueResult::ok(inner)
            } else {
                crate::ValueResult::err(byte)
            };
            raw.tag = tag;
            // SAFETY: every recognized tag selects initialized storage.
            let result = unsafe {
                prepared.as_mut_ptr().write(raw);
                *prepared.written_ptr() = 1;
                prepared.convert_output().map(AcquiredOutput::publish)
            };
            assert_eq!(result, status);
            assert_eq!(count, usize::from(status.is_ok()));
        }
    }

    #[test]
    fn stack_numeric_output_publishes_only_after_acquisition() {
        let mut slots = [MaybeUninit::<u32>::uninit(); 2];
        let mut count = 0;
        let output = NcOutput::from_slots(3, &mut slots, &mut count).unwrap();
        let mut prepared = output.prepare().unwrap();
        let mut written = 0;
        // SAFETY: prepared owns the two stack slots, separate from the local count.
        {
            let mut writer = unsafe { NcOutputWriter::<u32>::from_raw(3, prepared.as_mut_ptr(), 2, &mut written) }.unwrap();
            writer.extend_from_slice(&[10, 20]).unwrap();
        }
        unsafe {
            *prepared.written_ptr() = written;
            prepared.convert_output().unwrap().publish();
        }
        assert_eq!(count, 2);
        // SAFETY: complete successful acquisition published exactly these slots.
        assert_eq!(unsafe { slots.map(|slot| slot.assume_init()) }, [10, 20]);
    }
}
