use neocogi_com_sdk::{ComArc, ComRef, NcCopyFromBufferOffset, NcOutputWriter, NcStatus, NC_E_OUT_OF_RANGE, com_object};

#[allow(dead_code, unused_imports)]
mod bindings {
    include!(concat!(env!("OUT_DIR"), "/contracts.rs"));
}
use bindings::*;

#[com_object(interfaces(INativeValue))]
pub struct NativeValue {
    value: i32,
}

impl INativeValue for NativeValue {
    fn value(&self) -> Result<i32, NcStatus> {
        Ok(self.value)
    }
}

#[com_object(interfaces(INativeCalculator))]
pub struct NativeCalculator;

/// Inherited calls use the same concrete calculator allocation from C.
impl INativeValue for NativeCalculator {
    fn value(&self) -> Result<i32, NcStatus> {
        Ok(23)
    }
}

impl INativeCalculator for NativeCalculator {
    fn add(&self, a: i32, b: i32) -> Result<i32, NcStatus> {
        Ok(a + b)
    }

    fn reset(&self) -> Result<(), NcStatus> {
        Ok(())
    }

    fn make_value(&self, value: i32) -> Result<ComArc<INativeValueAbi>, NcStatus> {
        let unknown = ComArc::<neocogi_com_sdk::IUnknown>::new(NativeValue { value });
        unknown.query()
    }

    fn read_value(&self, value: ComRef<'_, INativeValueAbi>) -> Result<i32, NcStatus> {
        value.value()
    }

    fn sum_buffer(&self, input: NcCopyFromBufferOffset<'_, u8>) -> Result<u64, NcStatus> {
        Ok(input.as_slice().iter().fold(input.offset(), |sum, byte| sum.wrapping_add(u64::from(*byte))))
    }

    fn fill_buffer(&self, mut output: NcOutputWriter<'_, u8>) -> Result<(), NcStatus> {
        let offset = output.offset();
        for index in 0..output.capacity() {
            let index = u64::try_from(index).map_err(|_| NC_E_OUT_OF_RANGE)?;
            let value = offset.checked_add(index).ok_or(NC_E_OUT_OF_RANGE)?;
            output.push(u8::try_from(value).map_err(|_| NC_E_OUT_OF_RANGE)?)?;
        }
        Ok(())
    }

    fn transform(&self, input: NativeAggregate) -> Result<NativeAggregate, NcStatus> {
        Ok(NativeAggregate {
            tag: input.tag.wrapping_add(1),
            count: input.count.wrapping_add(2),
            value: input.value.wrapping_add(3),
        })
    }
}

#[com_object(interfaces(INativeChoice))]
/// Stateless native implementation reached only after foreign input validation.
struct Choice;
impl INativeChoice for Choice {
    fn echo(&self, value: NativeChoice) -> Result<NativeChoice, NcStatus> {
        Ok(value)
    }
    /// A short query reports required capacity without initializing any prefix.
    fn output(&self, mut output: NcOutputWriter<'_, NativeChoice>) -> Result<u32, NcStatus> {
        if output.capacity() >= 2 {
            output.extend_from_slice(&[NativeChoice::Flag(true), NativeChoice::Empty])?;
        }
        Ok(2)
    }

    fn copied(&self, _mode: u32) -> NativeChoice {
        NativeChoice::Flag(true)
    }

    fn checked_copied(&self, mode: u32) -> Result<NativeChoice, NcStatus> {
        Ok(self.copied(mode))
    }
}

#[cfg(test)]
mod fixed_arrays {
    use super::*;
    use core::ffi::c_void;
    use neocogi_com_sdk::ComValue;

    /// Single checked wire for a top-level fixed array.
    type Direct = <[u32; 3] as ComValue>::AbiRepr;
    /// Checked nested arrays plus scalars in a copied record.
    type Record = <NativeArrayRecord as ComValue>::AbiRepr;
    /// A real buffer element containing two fixed arrays.
    type Rows = [[u32; 2]; 2];
    type RowWire = <Rows as ComValue>::AbiRepr;

    // Independent C signature declarations exercise these exact generated slots.
    unsafe extern "C" {
        fn nc_c_exercise_fixed_arrays(
            object: *mut c_void,
            rotate: unsafe extern "C" fn(*mut c_void, Direct, *mut Direct) -> NcStatus,
            increment: unsafe extern "C" fn(*mut c_void, Record, *mut Record) -> NcStatus,
            transfer: unsafe extern "C" fn(*mut c_void, u64, u64, *const RowWire, u64, u64, *mut RowWire, *mut u64) -> NcStatus,
        ) -> i32;
    }

    /// Distinct values let the native peer observe element, record and buffer layout.
    #[com_object(INativeArrays)]
    struct Arrays;

    impl INativeArrays for Arrays {
        fn rotate(&self, [first, second, third]: [u32; 3]) -> Result<[u32; 3], NcStatus> {
            Ok([second, third, first])
        }

        fn increment(&self, mut record: NativeArrayRecord) -> Result<NativeArrayRecord, NcStatus> {
            for value in record.values.iter_mut().flatten() {
                *value = value.wrapping_add(1);
            }
            record.tail = record.tail.wrapping_add(1);
            Ok(record)
        }

        fn transfer(&self, input: NcCopyFromBufferOffset<'_, Rows>, mut output: NcOutputWriter<'_, Rows>) -> Result<(), NcStatus> {
            if input.offset() != 5 || output.offset() != 9 {
                return Err(NC_E_OUT_OF_RANGE);
            }
            for &value in input.as_slice().iter().rev() {
                output.push(value)?;
            }
            Ok(())
        }
    }

    /// Strict C calls by-value slots and walks a two-element buffer by C stride.
    #[test]
    fn native_c_calls_portable_fixed_array_wires() {
        let owner = ComArc::<INativeArraysAbi>::new(Arrays);
        let raw = owner.as_raw();
        // SAFETY: The owner supplies its live object and exact generated slots.
        // The C fixture supplies complete, properly aligned input and output wires.
        let result = unsafe {
            let table = &*raw.vtable;
            nc_c_exercise_fixed_arrays(raw.object, table.rotate, table.increment, table.transfer)
        };
        assert_eq!(result, 0);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use neocogi_com_sdk::{ComInterface, IUnknown, NC_E_POINTER, NC_OK, NcDebugApi, NcInterfaceDescriptor, NcInterfaceId, NcPluginApi, NcPluginInfo};

    #[repr(C)]
    struct NativeCResults {
        sum: i32,
        made_value: i32,
        borrowed_value: i32,
        reset_status: i32,
        null_reset_status: i32,
        null_method_status: i32,
        add_ref_count: u32,
        release_extra_count: u32,
        release_query_count: u32,
        release_value_count: u32,
        buffer_sum: u64,
        filled_buffer: [u8; 4],
        null_copy_from_status: i32,
        null_copy_to_status: i32,
        zero_copy_from_status: i32,
        zero_copy_to_status: i32,
        aggregate: <NativeAggregate as neocogi_com_sdk::ComValue>::AbiRepr,
    }

    impl Default for NativeCResults {
        fn default() -> Self {
            // SAFETY: all fields are unrestricted scalar wire values; zero is valid.
            unsafe { core::mem::zeroed() }
        }
    }

    #[repr(C)]
    struct NativeAbiLayouts {
        interface_descriptor_size: usize,
        interface_qualified_name_offset: usize,
        interface_method_count_offset: usize,
        interface_methods_offset: usize,
        runtime_plugin_register_offset: usize,
        runtime_plugin_count_offset: usize,
        runtime_plugin_info_offset: usize,
        runtime_size: usize,
        runtime_plugin_infos_offset: usize,
        plugin_info_size: usize,
        plugin_factory_offset: usize,
        plugin_dependencies_offset: usize,
        plugin_dependency_count_offset: usize,
        plugin_registration_offset: usize,
        factory_result_size: usize,
        debug_first_function_offset: usize,
        descriptor_size: usize,
        descriptor_plugin_id_offset: usize,
        descriptor_acquire_offset: usize,
        host_size: usize,
        host_abi_magic_offset: usize,
        host_abi_version_offset: usize,
        host_runtime_offset: usize,
        host_debug_offset: usize,
        host_persistence_offset: usize,
        aggregate_size: usize,
        aggregate_align: usize,
        aggregate_count_offset: usize,
        aggregate_value_offset: usize,
        owner_size: usize,
        owner_align: usize,
        owner_view_offset: usize,
        lender_size: usize,
        lender_align: usize,
        lender_view_offset: usize,
        weak_size: usize,
        weak_align: usize,
        weak_control_offset: usize,
        type_info_size: usize,
        type_info_align: usize,
        boxed_header_size: usize,
        boxed_header_align: usize,
    }

    unsafe extern "C" {
        /// Borrows one owner and checks C-local digest copies, every byte and absence.
        fn nc_c_exercise_signature(object: neocogi_com_sdk::NcRawSharedLender<IUnknown>, expected: *const NcInterfaceId, mismatch: NcStatus) -> i32;

        fn nc_c_exercise_calculator(
            unknown: neocogi_com_sdk::NcRawSharedLender<IUnknown>,
            calculator_interface_id: *const NcInterfaceId,
            results: *mut NativeCResults,
            pointer_status: NcStatus,
        ) -> NcStatus;

        fn nc_c_validate_abi_layouts(layouts: *const NativeAbiLayouts) -> i32;
        /// C allocates both lifetime layouts and owns their cleanup callbacks.
        fn nc_c_exercise_split_lifetimes(rust_root: *const NcInterfaceId, rust_size: usize, rust_align: usize) -> i32;

        /// Consumes the strong owner and verifies terminal expiration in C.
        fn nc_c_exercise_weak(owned: neocogi_com_sdk::NcRawSharedOwner<IUnknown>, requested: *const NcInterfaceId) -> i32;
    }

    /// Independent C storage and callbacks implement both ownership contracts.
    #[test]
    fn native_c_uses_distinct_shared_and_boxed_lifetime_states() {
        use neocogi_com_sdk::lifetime::NcSharedLifetimeState;
        // SAFETY: C grants the storage and consumes every acquired reference.
        assert_eq!(
            unsafe {
                nc_c_exercise_split_lifetimes(
                    &IUnknown::INTERFACE_ID,
                    core::mem::size_of::<NcSharedLifetimeState>(),
                    core::mem::align_of::<NcSharedLifetimeState>(),
                )
            },
            1
        );
    }

    /// An independent C caller can negotiate using its own fixed-width digest.
    #[test]
    fn native_c_checks_signature_contents_and_absence() {
        let owner = ComArc::<IUnknown>::new(NativeCalculator);
        // SAFETY: The sole owner and static identity remain live; C balances
        // its successful query and never retains the borrowed stack digest.
        assert_eq!(
            unsafe { nc_c_exercise_signature(owner.as_raw_lender(), &INativeCalculatorAbi::INTERFACE_ID, neocogi_com_sdk::NC_E_ABI_VERSION) },
            1
        );
    }

    unsafe extern "C" {
        /// Exercises the generated slot using C-owned raw tag and payload records.
        fn nc_c_exercise_choice(
            object: *mut core::ffi::c_void,
            echo: unsafe extern "C" fn(
                *mut core::ffi::c_void,
                <NativeChoice as neocogi_com_sdk::ComValue>::AbiRepr,
                *mut <NativeChoice as neocogi_com_sdk::ComValue>::AbiRepr,
            ) -> NcStatus,
            invalid_tag: NcStatus,
            invalid_bool: NcStatus,
        ) -> i32;
    }

    /// C sees a fixed wire record even though the Rust provider uses a native enum.
    #[test]
    fn native_c_validates_copied_enum_tags_and_boolean_payloads() {
        let choice = ComArc::<INativeChoiceAbi>::new(Choice);
        let raw = choice.as_raw();
        // SAFETY: the owned object/table outlive the C call; C provides initialized
        // wire inputs and writable outputs and never retains either pointer.
        assert_eq!(
            unsafe {
                nc_c_exercise_choice(
                    raw.object,
                    (*raw.vtable).echo,
                    neocogi_com_sdk::NC_E_INVALID_TAG,
                    neocogi_com_sdk::NC_E_INVALID_ARG,
                )
            },
            1
        );
    }

    /// Plain C retains/releases the weak token and promotes the exact generated contract.
    #[test]
    fn native_c_can_consume_weak_lifetimes() {
        let owner = ComArc::<IUnknown>::new(NativeCalculator);
        // SAFETY: C consumes this sole owner and balances every acquired strong/weak reference.
        assert_eq!(unsafe { nc_c_exercise_weak(owner.into_raw(), &INativeCalculatorAbi::INTERFACE_ID) }, 1);
    }

    fn native_abi_layouts() -> NativeAbiLayouts {
        use core::mem::{align_of, offset_of, size_of};
        use neocogi_com_sdk::{
            NcRawSharedLender, NcRawSharedOwner, NcSharedWeakRaw,
            lifetime::{NcBoxedLifetimeState, NcObjectTypeInfo},
        };

        NativeAbiLayouts {
            interface_descriptor_size: core::mem::size_of::<NcInterfaceDescriptor>(),
            interface_qualified_name_offset: core::mem::offset_of!(NcInterfaceDescriptor, qualified_name),
            interface_method_count_offset: core::mem::offset_of!(NcInterfaceDescriptor, method_count),
            interface_methods_offset: core::mem::offset_of!(NcInterfaceDescriptor, methods),
            runtime_plugin_register_offset: core::mem::offset_of!(NcPluginApi, register_plugin_descriptor),
            runtime_plugin_count_offset: core::mem::offset_of!(NcPluginApi, plugin_count),
            runtime_plugin_info_offset: core::mem::offset_of!(NcPluginApi, plugin_info),
            runtime_size: core::mem::size_of::<NcPluginApi>(),
            runtime_plugin_infos_offset: core::mem::offset_of!(NcPluginApi, plugin_infos),
            plugin_info_size: core::mem::size_of::<NcPluginInfo>(),
            plugin_factory_offset: core::mem::offset_of!(NcPluginInfo, factory),
            plugin_dependencies_offset: core::mem::offset_of!(NcPluginInfo, dependencies),
            plugin_dependency_count_offset: core::mem::offset_of!(NcPluginInfo, dependency_count),
            plugin_registration_offset: core::mem::offset_of!(NcPluginInfo, registration),
            factory_result_size: core::mem::size_of::<neocogi_com_sdk::NcFactoryResult>(),
            debug_first_function_offset: core::mem::offset_of!(NcDebugApi, create_messenger),
            descriptor_size: core::mem::size_of::<neocogi_com_sdk::NcPluginDescriptor>(),
            descriptor_plugin_id_offset: core::mem::offset_of!(neocogi_com_sdk::NcPluginDescriptor, plugin_id),
            descriptor_acquire_offset: core::mem::offset_of!(neocogi_com_sdk::NcPluginDescriptor, acquire),
            host_size: core::mem::size_of::<neocogi_com_sdk::NcHostApi>(),
            host_abi_magic_offset: core::mem::offset_of!(neocogi_com_sdk::NcHostApi, abi_magic),
            host_abi_version_offset: core::mem::offset_of!(neocogi_com_sdk::NcHostApi, abi_version),
            host_runtime_offset: core::mem::offset_of!(neocogi_com_sdk::NcHostApi, runtime),
            host_debug_offset: core::mem::offset_of!(neocogi_com_sdk::NcHostApi, debug),
            host_persistence_offset: core::mem::offset_of!(neocogi_com_sdk::NcHostApi, persistence),
            aggregate_size: core::mem::size_of::<<NativeAggregate as neocogi_com_sdk::ComValue>::AbiRepr>(),
            aggregate_align: core::mem::align_of::<<NativeAggregate as neocogi_com_sdk::ComValue>::AbiRepr>(),
            aggregate_count_offset: core::mem::offset_of!(<NativeAggregate as neocogi_com_sdk::ComValue>::AbiRepr, count),
            aggregate_value_offset: core::mem::offset_of!(<NativeAggregate as neocogi_com_sdk::ComValue>::AbiRepr, value),
            owner_size: size_of::<NcRawSharedOwner<IUnknown>>(),
            owner_align: align_of::<NcRawSharedOwner<IUnknown>>(),
            owner_view_offset: offset_of!(NcRawSharedOwner<IUnknown>, view),
            lender_size: size_of::<NcRawSharedLender<IUnknown>>(),
            lender_align: align_of::<NcRawSharedLender<IUnknown>>(),
            lender_view_offset: offset_of!(NcRawSharedLender<IUnknown>, view),
            weak_size: size_of::<NcSharedWeakRaw>(),
            weak_align: align_of::<NcSharedWeakRaw>(),
            weak_control_offset: offset_of!(NcSharedWeakRaw, control),
            type_info_size: size_of::<NcObjectTypeInfo>(),
            type_info_align: align_of::<NcObjectTypeInfo>(),
            boxed_header_size: size_of::<NcBoxedLifetimeState>(),
            boxed_header_align: align_of::<NcBoxedLifetimeState>(),
        }
    }

    #[test]
    fn native_c_can_consume_generated_com_abi() {
        let unknown: ComArc<IUnknown> = ComArc::<IUnknown>::new(NativeCalculator);
        let mut results = NativeCResults::default();

        let status = unsafe { nc_c_exercise_calculator(unknown.as_raw_lender(), &INativeCalculatorAbi::INTERFACE_ID, &mut results, NC_E_POINTER) };

        assert_eq!(status, NC_OK);
        assert_eq!(results.sum, 5);
        assert_eq!(results.made_value, 42);
        assert_eq!(results.borrowed_value, 42);
        assert_eq!(results.reset_status, NC_OK.code());
        assert_eq!(results.null_reset_status, NC_E_POINTER.code());
        assert_eq!(results.null_method_status, NC_E_POINTER.code());
        assert_eq!(results.add_ref_count, 3);
        assert_eq!(results.release_extra_count, 2);
        assert_eq!(results.release_query_count, 1);
        assert_eq!(results.release_value_count, 0);
        assert_eq!(results.buffer_sum, 25);
        assert_eq!(results.filled_buffer, [7, 8, 9, 10]);
        assert_eq!(results.null_copy_from_status, NC_E_POINTER.code());
        assert_eq!(results.null_copy_to_status, NC_E_POINTER.code());
        assert_eq!(results.zero_copy_from_status, NC_OK.code());
        assert_eq!(results.zero_copy_to_status, NC_OK.code());
        assert_eq!(
            unsafe { <NativeAggregate as neocogi_com_sdk::ComValue>::decode_value(&results.aggregate, &mut Default::default()) }.unwrap(),
            NativeAggregate { tag: 4, count: 7, value: 14 }
        );
        assert_eq!(unsafe { nc_c_validate_abi_layouts(&native_abi_layouts()) }, 1);
    }
}

#[cfg(test)]
unsafe extern "C" {
    /// C reads the explicit prefix count and verifies inactive tail bytes stay untouched.
    fn nc_c_exercise_choice_output(
        object: *mut core::ffi::c_void,
        output: unsafe extern "C" fn(
            *mut core::ffi::c_void,
            u64,
            u64,
            *mut <NativeChoice as neocogi_com_sdk::ComValue>::AbiRepr,
            *mut u64,
            *mut u32,
        ) -> NcStatus,
        pointer_status: NcStatus,
    ) -> i32;
}

/// Independently written C storage need not contain valid native enum/bool values on entry.
#[cfg(test)]
#[test]
fn c_output_getter_uses_fresh_wire_storage_and_separate_prefix_count() {
    let source = ComArc::<INativeChoiceAbi>::new(Choice);
    let raw = source.as_raw();
    // SAFETY: C invokes the exact raw signature using live, aligned foreign slots.
    assert_eq!(
        unsafe { nc_c_exercise_choice_output(raw.object, (*raw.vtable).output, neocogi_com_sdk::NC_E_POINTER) },
        1
    );
}

#[cfg(test)]
mod host_abi;
#[cfg(test)]
mod lifetime_abi;
#[cfg(test)]
mod persistence_abi;

#[cfg(test)]
mod callable_slots {
    use super::*;
    use core::{ffi::c_void, mem::MaybeUninit};
    use std::{
        cell::{Cell, RefCell},
        panic::{AssertUnwindSafe, catch_unwind},
    };
    use neocogi_com_sdk::{
        ComBox, ComInterface, ComMut, ComRaw, ComValue, NcScopedResultCallback, NC_E_BUSY, NC_E_DROPPED, NC_E_INVALID_ARG, NC_E_INVALID_TAG, NC_E_POINTER,
        NC_OK, ValueOption,
    };

    /// Real generated provider with a replaceable field and a stable lender.
    #[com_object(INativeCapability)]
    struct Capability {
        /// The field is borrowed until the visitor returns.
        value: RefCell<Option<ComArc<INativeValueAbi>>>,
        /// Direct loans from this owner survive the call while the receiver lives.
        stable: ComArc<INativeValueAbi>,
    }

    impl INativeCapability for Capability {
        fn find(&self, mode: u32) -> Option<ComArc<INativeValueAbi>> {
            (mode == 0).then(|| self.value.try_borrow().ok()?.clone()).flatten()
        }

        fn load(&self, mode: u32) -> Result<Option<ComArc<INativeValueAbi>>, NcStatus> {
            match mode {
                0 => self.value.try_borrow().map(|field| field.clone()).map_err(|_| NC_E_BUSY),
                2 => Err(NC_E_DROPPED),
                _ => Ok(None),
            }
        }

        fn observed<R>(&self, mode: u32, lend: impl for<'loan> FnOnce(Result<Option<ComRef<'loan, INativeValueAbi>>, NcStatus>) -> R) -> R {
            match mode {
                0 => match self.value.try_borrow() {
                    Ok(field) => lend(Ok(field.as_ref().map(ComArc::as_com_ref))),
                    Err(_) => lend(Err(NC_E_BUSY)),
                },
                2 => lend(Err(NC_E_DROPPED)),
                _ => lend(Ok(None)),
            }
        }

        fn read(&self, loan: Option<ComRef<'_, INativeValueAbi>>) -> Result<i32, NcStatus> {
            Ok(loan.map(|value| value.value()).transpose()?.unwrap_or(-1))
        }

        fn invalidate(&self) -> Result<(), NcStatus> {
            let old = self.value.try_borrow_mut().map_err(|_| NC_E_BUSY)?.take();
            drop(old);
            Ok(())
        }

        fn invalidate_borrowed(&self, mut target: ComMut<'_, INativeBoxedActionsAbi>) {
            target.invalidate();
        }

        fn stable(&self, mode: u32) -> Result<Option<ComRef<'_, INativeValueAbi>>, NcStatus> {
            match mode {
                0 => Ok(Some(self.stable.as_com_ref())),
                2 => Err(NC_E_DROPPED),
                _ => Ok(None),
            }
        }

        fn direct_loan(&self, mode: u32) -> Option<ComRef<'_, INativeValueAbi>> {
            (mode == 0).then(|| self.stable.as_com_ref())
        }
    }

    /// A uniquely owned target with ordinary mutable receiver access.
    #[com_object(interfaces(INativeBoxedActions), ownership = exclusive)]
    struct BoxedActions {
        /// The advertised optional value.
        value: Option<ComArc<INativeValueAbi>>,
        /// The exposed child loan depends on this owner.
        child: Option<ComBox<INativeBoxedActionsAbi>>,
    }

    impl INativeBoxedActions for BoxedActions {
        fn find(&self) -> Option<ComArc<INativeValueAbi>> {
            self.value.clone()
        }

        fn invalidate(&mut self) {
            self.value = None;
        }

        fn child(&self) -> Result<ComRef<'_, INativeBoxedActionsAbi>, NcStatus> {
            self.child.as_ref().map(ComBox::as_com_ref).ok_or(NC_E_DROPPED)
        }

        fn child_mut(&mut self) -> Result<ComMut<'_, INativeBoxedActionsAbi>, NcStatus> {
            self.child.as_mut().map(ComBox::as_com_mut).ok_or(NC_E_DROPPED)
        }

        fn visit_child<R>(&mut self, lend: impl for<'loan> FnOnce(Option<ComMut<'loan, INativeBoxedActionsAbi>>) -> R) -> R {
            lend(self.child.as_mut().map(ComBox::as_com_mut))
        }

        fn replace_child(&mut self, child: ComBox<INativeBoxedActionsAbi>, position: u32) -> Result<(), NcStatus> {
            if position != 7 {
                return Err(NC_E_INVALID_ARG);
            }
            self.child = Some(child);
            Ok(())
        }
    }

    #[test]
    fn guarded_visit_rejects_only_replacement_of_the_borrowed_field() {
        let receiver = capability();
        let alias = receiver.clone();
        let observed = INativeCapabilityAbi::with_observed(receiver.as_com_ref(), 0, |loan| {
            assert_eq!(alias.invalidate(), Err(NC_E_BUSY));
            assert_eq!(alias.stable(0).unwrap().unwrap().value(), Ok(42));
            loan.value().unwrap()
        });
        assert_eq!(observed, Ok(Some(42)));
        alias.invalidate().unwrap();
        assert!(receiver.find(0).is_none());
    }

    unsafe extern "C" {
        fn nc_c_copied_choice(object: *mut c_void, mode: u32, out: *mut <NativeChoice as ComValue>::AbiRepr) -> NcStatus;
        fn nc_c_matches_callable_slot_layout(size: usize, align: usize, tag_offset: usize, payload_offset: usize) -> core::ffi::c_int;
        fn nc_c_exercise_callable_slots(source: ComRaw<INativeCapabilityAbi>, thread: extern "C" fn() -> *const c_void) -> i32;
        fn nc_c_exercise_boxed_loan_slots(
            source: ComRaw<INativeCapabilityAbi>,
            root: ComRaw<INativeBoxedActionsAbi>,
            thread: extern "C" fn() -> *const c_void,
        ) -> i32;
        fn nc_c_move_boxed_child(root: ComRaw<INativeBoxedActionsAbi>, child: ComRaw<INativeBoxedActionsAbi>) -> NcStatus;
        fn nc_c_absent_required_boxed_result(object: *mut c_void, out: *mut ComRaw<INativeBoxedActionsAbi>) -> NcStatus;
        fn nc_c_adverse_optional_result(object: *mut c_void, mode: u32, out: *mut ValueOption<ComArc<INativeValueAbi>>) -> NcStatus;
        fn nc_c_adverse_scoped_result(object: *mut c_void, mode: u32, context: *mut c_void, visit: Option<NcScopedResultCallback<INativeValueAbi>>)
        -> NcStatus;
    }

    thread_local! {
        static NATIVE_THREAD: Cell<u8> = const { Cell::new(0) };
        static OWNED_REJECTIONS: Cell<u32> = const { Cell::new(0) };
    }

    /// Returns an identity C can compare on every platform without a native thread API.
    extern "C" fn native_thread() -> *const c_void {
        NATIVE_THREAD.with(|thread| thread.as_ptr().cast())
    }

    /// A readable table with the wrong IID makes the error observable without
    /// requiring the caller to invoke either the getter or the cleanup callback.
    static WRONG_BORROWED_TABLE: INativeValueVTable = INativeValueVTable {
        unknown: neocogi_com_sdk::IUnknownVTable {
            interface_id: &<neocogi_com_sdk::IUnknown as neocogi_com_sdk::ComInterface>::INTERFACE_ID,
        },
        ..INativeValueVtblFor::<NativeValue>::VTABLE
    };

    /// Uses the live exact lender but independently controls the tagged output.
    unsafe extern "C" fn adverse_borrowed_result(object: *mut c_void, mode: u32, out: *mut ValueOption<ComRaw<INativeValueAbi>>) -> NcStatus {
        if mode == 2 {
            return NC_E_DROPPED;
        }
        // SAFETY: This replacement table belongs to a live Capability receiver.
        let backing = unsafe { nc_rust_optional_lender(object) };
        let (present, pair) = match mode {
            0 => (0, ComRaw { vtable: &WRONG_BORROWED_TABLE, ..backing }),
            1 => (1, ComRaw { vtable: core::ptr::null(), ..backing }),
            3 => (1, ComRaw { vtable: &WRONG_BORROWED_TABLE, ..backing }),
            4 => (1, ComRaw { object: core::ptr::null_mut(), ..backing }),
            5 => (2, ComRaw { vtable: &WRONG_BORROWED_TABLE, ..backing }),
            6 => (1, backing),
            _ => (1, ComRaw::null()),
        };
        // SAFETY: The caller provides one aligned writable tagged out slot. The
        // backing field keeps exact present loans live for the receiver borrow.
        unsafe { out.write(ValueOption { present, payload: MaybeUninit::new(pair) }) };
        if mode == 0 || mode == 6 { NcStatus::from_code(1) } else { NC_OK }
    }

    /// Lends the exact stable field used by C for its tagged fixture responses.
    ///
    /// # Safety
    ///
    /// C calls this only with the live Capability receiver, without keeping the
    /// raw pair beyond that receiver's borrow. The pair transfers no ownership.
    #[unsafe(no_mangle)]
    unsafe extern "C" fn nc_rust_optional_lender(object: *mut c_void) -> ComRaw<INativeValueAbi> {
        // SAFETY: The fixture's independently authored table uses Capability storage.
        let receiver = unsafe { <Capability as neocogi_com_sdk::ComObject>::borrow_abi_ref(core::ptr::NonNull::new(object).unwrap()) }.unwrap();
        receiver.stable.as_raw()
    }

    /// Copies one live shared owner from the stable field for the C result.
    ///
    /// # Safety
    ///
    /// C supplies the live Capability receiver and must settle the transfer.
    #[unsafe(no_mangle)]
    unsafe extern "C" fn nc_rust_owned_optional_value(object: *mut c_void) -> neocogi_com_sdk::NcRawSharedOwner<INativeValueAbi> {
        // SAFETY: The fixture's independently authored table uses Capability storage.
        let receiver = unsafe { <Capability as neocogi_com_sdk::ComObject>::borrow_abi_ref(core::ptr::NonNull::new(object).unwrap()) }.unwrap();
        receiver.stable.clone().into_raw()
    }

    #[com_object(INativeValue)]
    struct StaleValue;
    impl INativeValue for StaleValue {
        fn value(&self) -> Result<i32, NcStatus> {
            Ok(42)
        }
    }
    impl Drop for StaleValue {
        fn drop(&mut self) {
            OWNED_REJECTIONS.with(|count| count.set(count.get() + 1));
        }
    }

    const STALE_VALUE_DIGEST: [u8; 32] = {
        // SAFETY: The generated digest addresses permanent initialized bytes.
        let mut digest = unsafe { *INativeValueAbi::ABI_SIGNATURE.as_digest().unwrap() };
        digest[31] ^= 1;
        digest
    };
    static STALE_VALUE_ID: neocogi_com_sdk::NcInterfaceId =
        neocogi_com_sdk::NcInterfaceId::new(INativeValueAbi::IID, neocogi_com_sdk::NcAbiDigest::from_static(&STALE_VALUE_DIGEST));
    static STALE_VALUE_TABLE: INativeValueVTable = INativeValueVTable {
        unknown: neocogi_com_sdk::IUnknownVTable { interface_id: &STALE_VALUE_ID },
        ..INativeValueVtblFor::<StaleValue>::VTABLE
    };

    /// Provides one owned pair with the expected IID and a different digest.
    #[unsafe(no_mangle)]
    extern "C" fn nc_rust_stale_optional_value() -> neocogi_com_sdk::NcRawSharedOwner<INativeValueAbi> {
        let mut value = ComArc::<INativeValueAbi>::new(StaleValue).into_raw();
        value.view.vtable = &STALE_VALUE_TABLE;
        value
    }

    /// Admits a present raw proposal before writing a typed native output.
    #[unsafe(no_mangle)]
    unsafe extern "C" fn nc_rust_write_value_from_raw(
        raw: neocogi_com_sdk::NcRawSharedOwner<INativeValueAbi>,
        out: *mut ValueOption<ComArc<INativeValueAbi>>,
    ) -> NcStatus {
        match unsafe { neocogi_com_sdk::testing::try_shared_from_raw(raw) } {
            Ok(owner) => {
                // SAFETY: The C adapter forwards the generated caller's writable slot.
                unsafe {
                    out.write(ValueOption {
                        present: 1,
                        payload: MaybeUninit::new(owner),
                    })
                };
                NC_OK
            }
            Err(status) => status,
        }
    }

    /// Keeps the allocation and its shared lifecycle while selecting native C
    /// implementations for the optional and scoped result slots.
    static FOREIGN: INativeCapabilityVTable = INativeCapabilityVTable {
        find: nc_c_adverse_optional_result,
        load: nc_c_adverse_optional_result,
        observed: nc_c_adverse_scoped_result,
        stable: adverse_borrowed_result,
        direct_loan: adverse_borrowed_result,
        ..INativeCapabilityVtblFor::<Capability>::VTABLE
    };

    /// Both generated projections decode wires from one C implementation.
    static FOREIGN_CHOICE: INativeChoiceVTable = INativeChoiceVTable {
        copied: nc_c_copied_choice,
        checked_copied: nc_c_copied_choice,
        ..INativeChoiceVtblFor::<Choice>::VTABLE
    };

    /// These two C slots deliberately report absence where the contract requires a loan.
    static FOREIGN_REQUIRED_BOXED: INativeBoxedActionsVTable = INativeBoxedActionsVTable {
        child: nc_c_absent_required_boxed_result,
        child_mut: nc_c_absent_required_boxed_result,
        ..INativeBoxedActionsVtblFor::<BoxedActions>::VTABLE
    };

    /// Constructs an exact live Rust-backed receiver independently of the C table.
    fn capability() -> ComArc<INativeCapabilityAbi> {
        let value = ComArc::<INativeValueAbi>::new(NativeValue { value: 42 });
        ComArc::new(Capability {
            value: RefCell::new(Some(value.clone())),
            stable: value,
        })
    }

    /// Gives the native caller one child whose value can be invalidated through a returned loan.
    fn boxed_actions(value: ComArc<INativeValueAbi>) -> ComBox<INativeBoxedActionsAbi> {
        let child = ComBox::new(BoxedActions { value: Some(value), child: None });
        ComBox::new(BoxedActions { value: None, child: Some(child) })
    }

    /// Compares the Rust specialization against each independently authored equivalent C layout.
    fn check_c_optional_layout<T>() {
        use core::mem::{align_of, offset_of, size_of};

        type Wire<T> = ValueOption<T>;
        // SAFETY: The C checker receives plain size and offset values.
        assert_eq!(
            unsafe {
                nc_c_matches_callable_slot_layout(
                    size_of::<Wire<T>>(),
                    align_of::<Wire<T>>(),
                    offset_of!(Wire<T>, present),
                    offset_of!(Wire<T>, payload),
                )
            },
            1
        );
    }

    #[test]
    fn native_c_consumes_owned_optional_and_scoped_slots() {
        check_c_optional_layout::<ComRaw<INativeValueAbi>>();
        check_c_optional_layout::<ComArc<INativeValueAbi>>();
        check_c_optional_layout::<ComRaw<INativeBoxedActionsAbi>>();
        let receiver = capability();
        let mut root = boxed_actions(receiver.find(0).unwrap());
        let loan = root.as_com_mut();
        // SAFETY: the C fixture borrows the live shared and exclusive receivers,
        // calls the exact slots, and uses each child only within its lending borrow.
        assert_eq!(unsafe { nc_c_exercise_boxed_loan_slots(receiver.as_raw(), loan.as_raw(), native_thread) }, 0);
        // SAFETY: The exact receiver and all its lenders outlive the C call.
        assert_eq!(unsafe { nc_c_exercise_callable_slots(receiver.as_raw(), native_thread) }, 0);
        assert!(receiver.find(0).is_none());

        let value = ComArc::new(NativeValue { value: 73 });
        let child = ComBox::<INativeBoxedActionsAbi>::new(BoxedActions { value: Some(value), child: None });
        let identity = child.as_raw();
        // SAFETY: C receives a live exclusive reborrow of the root and an
        // independent sole child owner. Its exact slot transfers that owner.
        let status = unsafe { nc_c_move_boxed_child(root.as_com_mut().as_raw(), child.into_raw()) };
        assert_eq!(status, neocogi_com_sdk::NC_OK);
        let child = root.child().unwrap();
        assert_eq!(child.as_raw(), identity);
        assert_eq!(child.find().unwrap().value(), Ok(73));
    }

    #[test]
    fn generated_callers_validate_native_c_result_protocols() {
        let receiver = capability();
        let mut required_boxed = boxed_actions(receiver.find(0).unwrap()).into_raw();
        required_boxed.vtable = &FOREIGN_REQUIRED_BOXED;
        // SAFETY: the original boxed allocation transfers its sole owner. The
        // C slots use the exact native signature and write a valid pair shape.
        let mut required_boxed = unsafe { ComBox::<INativeBoxedActionsAbi>::from_raw(required_boxed) };
        assert!(matches!(required_boxed.child(), Err(NC_E_POINTER)));
        assert!(matches!(required_boxed.child_mut(), Err(NC_E_POINTER)));

        let mut raw = receiver.into_raw();
        raw.view.vtable = &FOREIGN;
        // SAFETY: The shared allocation transfers one reference. This exact
        // table uses the same lifecycle functions and provider storage.
        let receiver = unsafe { ComArc::<INativeCapabilityAbi>::from_raw(raw) };
        assert!(receiver.find(0).is_none());
        assert!(receiver.load(0).unwrap().is_none());
        assert!(receiver.stable(0).unwrap().is_none());
        assert!(receiver.direct_loan(0).is_none());
        for (mode, expected) in [(1, NC_E_POINTER), (2, NC_E_DROPPED)] {
            assert!(receiver.find(mode).is_none());
            assert_eq!(receiver.load(mode).unwrap_err(), expected);
            assert_eq!(receiver.stable(mode).unwrap_err(), expected);
            // The C function returned normally. The generated Rust caller
            // panics instead of exposing an invalid loan or hiding the status.
            assert!(catch_unwind(AssertUnwindSafe(|| receiver.direct_loan(mode))).is_err());
        }
        assert!(receiver.find(4).is_none());
        assert_eq!(receiver.load(4).unwrap_err(), NC_E_POINTER);
        assert!(receiver.find(5).is_none());
        assert_eq!(receiver.load(5).unwrap_err(), NC_E_INVALID_TAG);
        assert_eq!(receiver.stable(5).unwrap_err(), NC_E_INVALID_TAG);
        assert_eq!(receiver.stable(7).unwrap_err(), NC_E_POINTER);
        assert!(catch_unwind(AssertUnwindSafe(|| receiver.direct_loan(5))).is_err());
        assert_eq!(receiver.find(6).unwrap().value(), Ok(42));
        let owner = receiver.load(6).unwrap().unwrap();
        let loan = receiver.stable(6).unwrap().unwrap();
        assert_eq!(receiver.direct_loan(6).unwrap().as_raw(), loan.as_raw());
        assert_eq!(owner.as_raw(), loan.as_raw());
        assert_eq!(loan.value(), Ok(42));
        // SAFETY: into_raw transfers the one returned credit. The two
        // receiver fields and the boxed test child still own the allocation.
        assert_eq!(unsafe { neocogi_com_sdk::testing::release_shared(owner.into_raw()) }, 3);
        OWNED_REJECTIONS.with(|count| count.set(0));
        assert_eq!(receiver.load(3).unwrap_err(), neocogi_com_sdk::NC_E_ABI_VERSION);
        assert_eq!(OWNED_REJECTIONS.with(Cell::get), 1);
        assert!(receiver.find(3).is_none());
        assert_eq!(OWNED_REJECTIONS.with(Cell::get), 2);

        let mut choice = ComArc::<INativeChoiceAbi>::new(Choice).into_raw();
        choice.view.vtable = &FOREIGN_CHOICE;
        // SAFETY: The table uses the same shared receiver lifecycle and exact
        // interface identity. Each C getter writes only to its wire output.
        let choice = unsafe { ComArc::<INativeChoiceAbi>::from_raw(choice) };
        assert!(matches!(choice.copied(0), NativeChoice::Flag(true)));
        assert!(matches!(choice.checked_copied(0), Ok(NativeChoice::Flag(true))));
        for (mode, expected) in [(1, NC_E_INVALID_TAG), (2, NC_E_DROPPED)] {
            assert!(matches!(choice.checked_copied(mode), Err(status) if status == expected));
            assert!(catch_unwind(AssertUnwindSafe(|| choice.copied(mode))).is_err());
        }

        assert!(matches!(receiver.stable(3), Err(neocogi_com_sdk::NC_E_NOINTERFACE)));
        assert!(matches!(receiver.stable(4), Err(NC_E_POINTER)));
        assert_eq!(receiver.stable(1).unwrap_err(), NC_E_POINTER);
        assert_eq!(receiver.find(0).map(|owner| owner.value()), None);
        assert!(receiver.read(None).is_ok());
        fn visit(_: ComRef<'_, INativeValueAbi>) {
            panic!("absent or malformed delivery must skip the Rust visitor");
        }
        assert_eq!(INativeCapabilityAbi::with_observed(receiver.as_com_ref(), 0, visit), Ok(None::<()>));
        for (mode, expected) in [
            (1, NC_E_POINTER),
            (2, NC_E_DROPPED),
            (3, NC_E_INVALID_ARG),
            (4, NC_E_INVALID_ARG),
            (5, NC_E_INVALID_ARG),
            (6, NC_E_INVALID_TAG),
        ] {
            assert_eq!(INativeCapabilityAbi::with_observed(receiver.as_com_ref(), mode, visit), Err(expected));
        }
        assert_eq!(
            INativeCapabilityAbi::with_observed(receiver.as_com_ref(), 7, |loan| loan.value()),
            Ok(Some(Ok(42)))
        );
    }
}
