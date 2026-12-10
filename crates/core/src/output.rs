//! One-way copied output: implementation writers initialize raw slots, callers acquire results.
//!
//! Rust containers and writer layouts stay local to each library. Only an element
//! pointer, capacity, logical offset, and initialized-prefix count cross the ABI.
//! Old destination contents are never input. Restricted values remain raw until
//! every result has passed its recursive codec, and failed calls expose no result.

use core::{marker::PhantomData, mem::MaybeUninit};
use crate::{ComInlineValue, NcStatus, NC_E_OUT_OF_RANGE, NC_E_POINTER};
#[cfg(feature = "alloc")]
use alloc::vec::Vec;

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
        crate::check_buffer_output::<T>(capacity)?;
        let count = usize::try_from(capacity).map_err(|_| NC_E_OUT_OF_RANGE)?;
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
    /// caller validates its reported prefix before updating this thunk's count.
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
        if T::BORROW_ABI_REPR {
            // Identity admission requires no conversion budget. Individual and
            // bulk writes must use exactly the same direct-copy rule afterward.
            return self.extend_from_slice(core::slice::from_ref(&value));
        }
        let index = self.written();
        let slot = self.slots.get_mut(index).ok_or(NC_E_OUT_OF_RANGE)?;
        // Capacity admission prepaid every possible inline alternative. Content
        // still follows the same recursive typed codec as ordinary COM arguments.
        // SAFETY: ComInlineValue supplies self-contained Copy storage and its
        // MAX_COST was prepaid for every slot before implementation entry.
        let wire = unsafe { value.encode_prechecked() }?.0;
        slot.write(wire);
        *self.written += 1;
        Ok(())
    }

    /// Appends a native slice, retaining bulk-copy speed for wire-identical types.
    /// Insufficient space is rejected before any element from this slice is written.
    pub fn extend_from_slice(&mut self, values: &[T]) -> Result<(), NcStatus> {
        if values.len() > self.remaining() {
            return Err(NC_E_OUT_OF_RANGE);
        }
        match T::BORROW_ABI_REPR {
            true => {
                // SAFETY: the codec proves identical layout, unrestricted bits,
                // and identity conversion. Source and exclusive destination do
                // not overlap; the checked prefix has enough writable capacity.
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
            false => {
                for &value in values {
                    self.push(value)?;
                }
                Ok(())
            }
        }
    }
}

/// Caller-owned copied results with reusable native and, when needed, wire capacity.
///
/// Numeric wire-identical results allocate only native storage. Converted results
/// retain a second raw vector; it contains no resource capabilities or implementation
/// allocations. Acquiring an output view immediately discards previous results,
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
    /// Storage and limit checks occur inside the generated wrapper before owners
    /// are lent to the implementation. Constructing this argument does not allocate.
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
/// Preparation validates limits and reserves storage before implementation entry.
/// Only successful validation of every output publishes the new initialized
/// prefixes. Failure or abandonment leaves no published result; reusable caller
/// allocations remain caller-owned.
pub struct NcOutput<'a, T: ComInlineValue> {
    /// Keeps caller storage exclusively borrowed through validation and publication.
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
    /// Allocation-free native slots, permitted only with the identity-wire proof.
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

/// Prepared output with writable wire storage and a private count for one ABI call.
///
/// Only a successfully converted output can publish its prefix.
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
#[doc(hidden)]
pub struct PreparedOutput<'a, T: ComInlineValue> {
    /// Exclusive destination, still visibly empty.
    output: NcOutput<'a, T>,
    /// Implementation-reported prefix, checked before reading the wire.
    written: u64,
}

/// A validated prefix awaiting successful acquisition of its sibling outputs.
/// Dropping or forgetting this guard leaves the destination's length at zero.
#[doc(hidden)]
pub struct AcquiredOutput<'a, T: ComInlineValue> {
    /// Retains exclusive access to the initialized prefix until publication.
    target: OutputTarget<'a, T>,
    /// Checked number of native elements ready for publication.
    count: usize,
}

impl<'a, T: ComInlineValue> NcOutput<'a, T> {
    /// Borrows allocation-free slots for values with proven identity wire layout.
    /// Restricted booleans/enums require the allocation-backed output buffer.
    /// The supplied count publishes only after the whole generated call succeeds.
    pub fn from_slots(offset: u64, slots: &'a mut [MaybeUninit<T>], count: &'a mut usize) -> Result<Self, NcStatus> {
        match T::BORROW_ABI_REPR {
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
    /// Admits fresh capacity and reserves storage before dispatch.
    /// A forwarded writer already established the same capacity and slot layout.
    /// View acquisition already discarded old results; preparation may short-circuit
    /// without visiting other supplied views. Completion guards discard new results.
    #[doc(hidden)]
    pub fn prepare(mut self) -> Result<PreparedOutput<'a, T>, NcStatus> {
        if !matches!(&self.target, OutputTarget::Forward { .. }) {
            crate::check_buffer_output::<T>(u64::try_from(self.capacity).map_err(|_| NC_E_OUT_OF_RANGE)?)?;
        }
        match &mut self.target {
            #[cfg(feature = "alloc")]
            OutputTarget::Buffer(buffer) => {
                // Native length is zero; reserve keeps earlier reusable capacity.
                buffer.values.try_reserve_exact(self.capacity).map_err(|_| crate::NC_E_OUT_OF_MEMORY)?;
                if !T::BORROW_ABI_REPR {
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
            OutputTarget::Buffer(buffer) => match T::BORROW_ABI_REPR {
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
    /// Acquires initialized results privately; no allocation or publication occurs.
    /// `acquirePrefix_ok_iff` in `proof/ComProof/Output.lean` models the
    /// count bound and the checks on the reported prefix.
    ///
    /// # Safety
    /// Call after implementation success with valid storage. A fitting reported
    /// count requires an initialized active prefix. The codec checks restricted
    /// contents before constructing native values.
    pub unsafe fn convert_output(mut self) -> Result<AcquiredOutput<'a, T>, NcStatus> {
        let count = usize::try_from(self.written).map_err(|_| NC_E_OUT_OF_RANGE)?;
        if count > self.output.capacity {
            return Err(NC_E_OUT_OF_RANGE);
        }
        match &mut self.output.target {
            #[cfg(feature = "alloc")]
            OutputTarget::Buffer(buffer) => {
                if !T::BORROW_ABI_REPR {
                    let native = &mut buffer.values.spare_capacity_mut()[..count];
                    let wires = &buffer.wires.spare_capacity_mut()[..count];
                    for (slot, wire) in native.iter_mut().zip(wires) {
                        // SAFETY: the implementation initialized the reported wire prefix.
                        // The native prefix stays outside the vector's length even
                        // if decoding fails, unwinds, or a sibling output is rejected.
                        let wire = unsafe { wire.assume_init_ref() };
                        slot.write(unsafe { T::decode_prechecked(wire) }?);
                    }
                }
            }
            // Identity-only slots need no conversion. Count publication still
            // waits until every output in the generated call has validated.
            OutputTarget::Direct { .. } => {}
            OutputTarget::Forward { slots, .. } => {
                if !T::BORROW_ABI_REPR {
                    for slot in &slots[..count] {
                        // SAFETY: successful nested implementation initialized active
                        // fields in the checked prefix. No native storage escapes.
                        let wire = unsafe { slot.assume_init_ref() };
                        unsafe { T::decode_prechecked(wire) }?;
                    }
                }
            }
        }
        Ok(AcquiredOutput { target: self.output.target, count })
    }
}

impl<T: ComInlineValue> AcquiredOutput<'_, T> {
    /// Exposes the validated prefix. Generated callers first acquire every output.
    pub fn publish(self) {
        match self.target {
            #[cfg(feature = "alloc")]
            OutputTarget::Buffer(buffer) => {
                // SAFETY: acquisition checked the count against reserved capacity.
                // Each slot contains a decoded T or was written by an identity codec.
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
