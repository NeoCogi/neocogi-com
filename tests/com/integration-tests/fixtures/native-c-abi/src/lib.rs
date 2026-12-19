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
    fn value(&self) -> i32 {
        self.value
    }
}

#[com_object(interfaces(INativeCalculator))]
pub struct NativeCalculator;

/// Inherited calls use the same concrete calculator allocation from C.
impl INativeValue for NativeCalculator {
    fn value(&self) -> i32 {
        23
    }
}

impl INativeCalculator for NativeCalculator {
    fn add(&self, a: i32, b: i32) -> i32 {
        a + b
    }

    fn reset(&self) {}

    fn make_value(&self, value: i32) -> ComArc<INativeValueAbi> {
        let unknown = ComArc::<neocogi_com_sdk::IUnknown>::new(NativeValue { value });
        unknown.query().expect("the object exposes INativeValue")
    }

    fn read_value(&self, value: ComRef<'_, INativeValueAbi>) -> i32 {
        value.value()
    }

    fn sum_buffer(&self, input: NcCopyFromBufferOffset<'_, u8>) -> u64 {
        input.as_slice().iter().fold(input.offset(), |sum, byte| sum.wrapping_add(u64::from(*byte)))
    }

    fn fill_buffer(&self, mut output: NcOutputWriter<'_, u8>) -> neocogi_com_sdk::ComResult<(), NcStatus> {
        neocogi_com_sdk::ComResult::from_fn(|| {
            let offset = output.offset();
            for index in 0..output.capacity() {
                let index = u64::try_from(index).map_err(|_| NC_E_OUT_OF_RANGE)?;
                let value = offset.checked_add(index).ok_or(NC_E_OUT_OF_RANGE)?;
                output.push(u8::try_from(value).map_err(|_| NC_E_OUT_OF_RANGE)?)?;
            }
            Ok(())
        })
    }

    fn transform(&self, input: NativeAggregate) -> NativeAggregate {
        NativeAggregate {
            tag: input.tag.wrapping_add(1),
            count: input.count.wrapping_add(2),
            value: input.value.wrapping_add(3),
        }
    }
}

#[com_object(interfaces(INativeChoice))]
/// Stateless native implementation reached only after foreign input validation.
struct Choice;
impl INativeChoice for Choice {
    fn echo(&self, value: NativeChoice) -> neocogi_com_sdk::ComResult<NativeChoice, NcStatus> {
        neocogi_com_sdk::ComResult::Ok(value)
    }
    /// A short query reports required capacity without initializing any prefix.
    fn output(&self, mut output: NcOutputWriter<'_, NativeChoice>) -> neocogi_com_sdk::ComResult<u32, NcStatus> {
        neocogi_com_sdk::ComResult::from_fn(|| {
            if output.capacity() >= 2 {
                output.extend_from_slice(&[NativeChoice::Flag(true), NativeChoice::Empty])?;
            }
            Ok(2)
        })
    }

    fn copied(&self, _mode: u32) -> NativeChoice {
        NativeChoice::Flag(true)
    }

    fn checked_copied(&self, mode: u32) -> neocogi_com_sdk::ComResult<NativeChoice, NcStatus> {
        neocogi_com_sdk::ComResult::Ok(self.copied(mode))
    }
}

#[cfg(test)]
mod fixed_arrays {
    use super::*;
    use core::ffi::c_void;
    use neocogi_com_sdk::{ComValue, ValueResult};

    /// Single checked wire for a top-level fixed array.
    type Direct = <[u32; 3] as ComValue>::AbiRepr;
    /// Checked nested arrays plus scalars in a copied record.
    type Record = <NativeArrayRecord as ComValue>::AbiRepr;
    /// A real buffer element containing two fixed arrays.
    type Rows = [[u32; 2]; 2];
    type RowWire = <Rows as ComValue>::AbiRepr;
    type OptionWire = <neocogi_com_sdk::ComOption<u32> as ComValue>::AbiRepr;

    // Independent C signature declarations exercise these exact generated slots.
    unsafe extern "C" {
        fn nc_c_exercise_fixed_arrays(
            object: *mut c_void,
            rotate: unsafe extern "C" fn(*mut c_void, Direct, *mut Direct),
            increment: unsafe extern "C" fn(*mut c_void, Record, *mut Record),
            transfer: unsafe extern "C" fn(*mut c_void, u64, u64, *const RowWire, u64, u64, *mut RowWire, *mut u64, *mut ValueResult<u8, NcStatus>),
        ) -> i32;
        fn nc_c_exercise_option_buffer(
            object: *mut c_void,
            read: unsafe extern "C" fn(*mut c_void, u64, u64, *const OptionWire, u64, *mut ValueResult<u32, NcStatus>),
            size: usize,
            align: usize,
            payload_offset: usize,
        ) -> i32;
    }

    /// Distinct values let the native peer observe element, record and buffer layout.
    #[com_object(INativeArrays)]
    struct Arrays;

    impl INativeArrays for Arrays {
        fn rotate(&self, [first, second, third]: [u32; 3]) -> [u32; 3] {
            [second, third, first]
        }

        fn increment(&self, mut record: NativeArrayRecord) -> NativeArrayRecord {
            for value in record.values.iter_mut().flatten() {
                *value = value.wrapping_add(1);
            }
            record.tail = record.tail.wrapping_add(1);
            record
        }

        fn transfer(&self, input: NcCopyFromBufferOffset<'_, Rows>, mut output: NcOutputWriter<'_, Rows>) -> neocogi_com_sdk::ComResult<(), NcStatus> {
            neocogi_com_sdk::ComResult::from_fn(|| {
                if input.offset() != 5 || output.offset() != 9 {
                    return Err(NC_E_OUT_OF_RANGE);
                }
                for &value in input.as_slice().iter().rev() {
                    output.push(value)?;
                }
                Ok(())
            })
        }

        fn read_options(&self, input: NcCopyFromBufferOffset<'_, neocogi_com_sdk::ComOption<u32>>, address: u64) -> neocogi_com_sdk::ComResult<u32, NcStatus> {
            neocogi_com_sdk::ComResult::from_fn(|| {
                use neocogi_com_sdk::ComOption;
                if input.offset() != 9 {
                    return Err(NC_E_OUT_OF_RANGE);
                }
                let values = input.as_slice();
                match values {
                    [] => Ok(0),
                    [ComOption::Some(value), ComOption::None] if values.as_ptr().addr() as u64 == address => Ok(*value),
                    _ => Err(neocogi_com_sdk::NC_E_INVALID_ARG),
                }
            })
        }
    }

    /// Both generated callers pass the original enum buffer. Empty calls still carry the offset.
    #[test]
    fn native_c_borrows_copied_options_without_conversion() {
        use core::mem::{align_of, offset_of, size_of};
        use neocogi_com_sdk::ComOption;

        let owner = ComArc::<INativeArraysAbi>::new(Arrays);
        let values = [ComOption::Some(42u32), ComOption::None];
        assert_eq!(owner.read_options(NcCopyFromBufferOffset::new(9, &values), values.as_ptr().addr() as u64), neocogi_com_sdk::ComResult::Ok(42));
        let raw = owner.as_raw();
        // SAFETY: the owner, exact vtable and C-created input arrays live through the calls.
        assert_eq!(unsafe {
            nc_c_exercise_option_buffer(
                raw.object,
                (*raw.vtable).read_options,
                size_of::<OptionWire>(),
                align_of::<OptionWire>(),
                offset_of!(OptionWire, payload),
            )
        }, 0);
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
    use neocogi_com_sdk::{ComInterface, IUnknown, NC_E_POINTER, NC_OK, NcDebugApi, NcInterfaceId, NcPluginApi, NcPluginInfo};

    #[repr(C)]
    struct NativeCResults {
        sum: i32,
        made_value: i32,
        borrowed_value: i32,
        add_ref_count: u32,
        release_extra_count: u32,
        release_query_count: u32,
        release_value_count: u32,
        buffer_sum: u64,
        filled_buffer: [u8; 4],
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
        identity_size: usize,
        identity_align: usize,
        identity_digest_offset: usize,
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
        shared_borrow_size: usize,
        shared_borrow_align: usize,
        shared_borrow_view_offset: usize,
        weak_size: usize,
        weak_align: usize,
        weak_control_offset: usize,
        type_info_size: usize,
        type_info_align: usize,
        boxed_header_size: usize,
        boxed_header_align: usize,
        class_table_size: usize,
        class_table_align: usize,
        class_unknown_offset: usize,
        class_type_id_offset: usize,
        class_schema_offset: usize,
        class_schema_len_offset: usize,
    }

    #[repr(C)]
    #[derive(Default)]
    struct NcLifecycleCounters {
        destroyed: core::ffi::c_uint,
        freed: core::ffi::c_uint,
    }

    unsafe extern "C" {
        fn nc_c_new_shared(counts: *mut NcLifecycleCounters) -> neocogi_com_sdk::NcRawSharedOwner<IUnknown>;
        fn nc_c_new_boxed(counts: *mut NcLifecycleCounters) -> neocogi_com_sdk::ComRaw<IUnknown>;

        /// Borrows one owner and checks C-local digest copies, every byte and absence.
        fn nc_c_exercise_signature(object: neocogi_com_sdk::NcRawSharedBorrow<IUnknown>, expected: *const NcInterfaceId, mismatch: NcStatus) -> i32;

        fn nc_c_exercise_calculator(
            unknown: neocogi_com_sdk::NcRawSharedBorrow<IUnknown>,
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

    #[test]
    fn native_c_owned_class_ids_are_read_from_the_allocation() {
        use neocogi_com_sdk::{ComBox, NcGuid, TypeId};

        let mut shared_counts = NcLifecycleCounters::default();
        let mut boxed_counts = NcLifecycleCounters::default();
        // SAFETY: Both C constructors return a genuine allocation with the
        // declared owner policy. Their cleanup counters outlive both owners.
        let shared = unsafe { ComArc::<IUnknown>::from_optional_raw(nc_c_new_shared(&mut shared_counts)) }.expect("C shared allocation");
        let boxed = unsafe { ComBox::<IUnknown>::try_from_raw(nc_c_new_boxed(&mut boxed_counts)) }.unwrap();
        assert_eq!(
            shared.com_typeid(),
            TypeId {
                guid: "e9b628e0-e2a4-54f4-82b1-434b1049b3f2".parse::<NcGuid>().unwrap()
            }
        );
        assert_eq!(
            boxed.com_typeid(),
            TypeId {
                guid: "9d834d8f-c817-58c7-9311-c98bf1a19935".parse::<NcGuid>().unwrap()
            }
        );
        drop((shared, boxed));
        assert_eq!((shared_counts.destroyed, shared_counts.freed), (1, 1));
        assert_eq!((boxed_counts.destroyed, boxed_counts.freed), (1, 1));
    }

    /// An independent C caller can negotiate using its own fixed-width digest.
    #[test]
    fn native_c_checks_signature_contents_and_absence() {
        let owner = ComArc::<IUnknown>::new(NativeCalculator);
        // SAFETY: The sole owner and static identity remain live; C balances
        // its successful query and never retains the borrowed stack digest.
        assert_eq!(
            unsafe { nc_c_exercise_signature(owner.as_raw_shared_borrow(), &INativeCalculatorAbi::INTERFACE_ID, neocogi_com_sdk::NC_E_ABI_VERSION) },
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
                *mut neocogi_com_sdk::ValueResult<<NativeChoice as neocogi_com_sdk::ComValue>::AbiRepr, NcStatus>,
            ),
            invalid_tag: NcStatus,
            invalid_bool: NcStatus,
        ) -> i32;
    }

    /// C sees a fixed wire record even though the Rust implementation uses a native enum.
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
            NcObjectUnknownVTable, NcRawSharedBorrow, NcRawSharedOwner, NcSharedWeakRaw,
            lifetime::{NcBoxedLifetimeState, NcObjectTypeInfo},
        };

        NativeAbiLayouts {
            identity_size: size_of::<NcInterfaceId>(),
            identity_align: align_of::<NcInterfaceId>(),
            identity_digest_offset: offset_of!(NcInterfaceId, abi_signature),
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
            shared_borrow_size: size_of::<NcRawSharedBorrow<IUnknown>>(),
            shared_borrow_align: align_of::<NcRawSharedBorrow<IUnknown>>(),
            shared_borrow_view_offset: offset_of!(NcRawSharedBorrow<IUnknown>, view),
            weak_size: size_of::<NcSharedWeakRaw>(),
            weak_align: align_of::<NcSharedWeakRaw>(),
            weak_control_offset: offset_of!(NcSharedWeakRaw, control),
            type_info_size: size_of::<NcObjectTypeInfo>(),
            type_info_align: align_of::<NcObjectTypeInfo>(),
            boxed_header_size: size_of::<NcBoxedLifetimeState>(),
            boxed_header_align: align_of::<NcBoxedLifetimeState>(),
            class_table_size: size_of::<NcObjectUnknownVTable>(),
            class_table_align: align_of::<NcObjectUnknownVTable>(),
            class_unknown_offset: offset_of!(NcObjectUnknownVTable, unknown),
            class_type_id_offset: offset_of!(NcObjectUnknownVTable, type_id),
            class_schema_offset: offset_of!(NcObjectUnknownVTable, schema),
            class_schema_len_offset: offset_of!(NcObjectUnknownVTable, schema_len),
        }
    }

    #[test]
    fn native_c_can_consume_generated_com_abi() {
        let unknown: ComArc<IUnknown> = ComArc::<IUnknown>::new(NativeCalculator);
        let mut results = NativeCResults::default();

        let status = unsafe { nc_c_exercise_calculator(unknown.as_raw_shared_borrow(), &INativeCalculatorAbi::INTERFACE_ID, &mut results, NC_E_POINTER) };

        assert_eq!(status, NC_OK);
        assert_eq!(results.sum, 5);
        assert_eq!(results.made_value, 42);
        assert_eq!(results.borrowed_value, 42);
        assert_eq!(results.add_ref_count, 3);
        assert_eq!(results.release_extra_count, 2);
        assert_eq!(results.release_query_count, 1);
        assert_eq!(results.release_value_count, 0);
        assert_eq!(results.buffer_sum, 25);
        assert_eq!(results.filled_buffer, [7, 8, 9, 10]);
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
            *mut neocogi_com_sdk::ValueResult<u32, NcStatus>,
        ),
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
        unsafe { nc_c_exercise_choice_output(raw.object, (*raw.vtable).output) },
        1
    );
}

#[cfg(test)]
mod host_abi;

#[cfg(test)]
mod return_slots;
#[cfg(test)]
mod lifetime_abi;
#[cfg(test)]
mod persistence_abi;

#[cfg(test)]
mod callable_slots {
    use super::*;
    use core::ffi::c_void;
    use std::{
        cell::{Cell, RefCell},
    };
    use neocogi_com_sdk::{
        ComBox, ComInterface, ComMut, ComOption, ComRaw, ComResult, ComValue, NcScopedCallback, NC_E_BUSY, NC_E_DROPPED, NC_E_INVALID_ARG, NC_E_INVALID_TAG, NC_E_POINTER,
        NcRawSharedOwner,
    };

    use super::bindings::NativeBorrow;

    /// Use the standard option combinators when checking a delivered value.
    fn rust_option<T>(value: ComOption<T>) -> Option<T> {
        value.into()
    }

    /// Real generated implementation with a replaceable field and a stable borrow source.
    #[com_object(INativeCapability)]
    struct Capability {
        /// The field is borrowed until the callback returns.
        #[com_persist(skip)]
        value: RefCell<Option<ComArc<INativeValueAbi>>>,
        /// Direct borrows from this owner survive the call while the receiver lives.
        stable: ComArc<INativeValueAbi>,
    }

    impl INativeCapability for Capability {
        fn find(&self, mode: u32) -> neocogi_com_sdk::ComResult<ComOption<ComArc<INativeValueAbi>>, NcStatus> {
            self.load(mode)
        }

        fn load(&self, mode: u32) -> neocogi_com_sdk::ComResult<ComOption<ComArc<INativeValueAbi>>, NcStatus> {
            neocogi_com_sdk::ComResult::from_fn(|| {
                match mode {
                    0 => self.value.try_borrow().map(|field| field.clone().into()).map_err(|_| NC_E_BUSY),
                    2 => Err(NC_E_DROPPED),
                    _ => Ok(ComOption::None),
                }
            })
        }

        fn observed<R>(&self, mode: u32, callback: impl for<'borrow> FnOnce(ComResult<ComOption<ComRef<'borrow, INativeValueAbi>>, NcStatus>) -> R) -> R {
            match mode {
                0 => match self.value.try_borrow() {
                    Ok(field) => callback(ComResult::Ok(field.as_ref().map(ComArc::as_com_ref).into())),
                    Err(_) => callback(ComResult::Err(NC_E_BUSY)),
                },
                2 => callback(ComResult::Err(NC_E_DROPPED)),
                _ => callback(ComResult::Ok(ComOption::None)),
            }
        }

        fn read(&self, borrow: ComOption<ComRef<'_, INativeValueAbi>>) -> ComResult<i32, NcStatus> {
            ComResult::Ok(rust_option(borrow).map(|value| value.value()).unwrap_or(-1))
        }

        fn invalidate(&self) -> neocogi_com_sdk::ComResult<(), NcStatus> {
            self.value.try_borrow_mut().map(|mut field| drop(field.take())).map_err(|_| NC_E_BUSY).into()
        }

        fn invalidate_borrowed(&self, mut target: ComMut<'_, INativeBoxedActionsAbi>) {
            target.invalidate()
        }

        fn stable(&self, mode: u32) -> neocogi_com_sdk::ComResult<ComOption<ComRef<'_, INativeValueAbi>>, NcStatus> {
            neocogi_com_sdk::ComResult::from_fn(|| {
                match mode {
                    0 => Ok(ComOption::Some(self.stable.as_com_ref())),
                    2 => Err(NC_E_DROPPED),
                    _ => Ok(ComOption::None),
                }
            })
        }

        fn direct_borrow(&self, mode: u32) -> neocogi_com_sdk::ComResult<ComOption<ComRef<'_, INativeValueAbi>>, NcStatus> {
            self.stable(mode)
        }

        fn read_borrow(&self, borrow: NativeBorrow<'_>) -> ComResult<i32, NcStatus> {
            ComResult::Ok(match borrow {
                NativeBorrow::Missing => -1,
                NativeBorrow::View(value) => value.value(),
                NativeBorrow::Number(value) => value,
            })
        }

        fn find_borrow(&self, mode: u32) -> neocogi_com_sdk::ComResult<NativeBorrow<'_>, NcStatus> {
            neocogi_com_sdk::ComResult::from_fn(|| {
                match mode {
                    0 => Ok(NativeBorrow::View(self.stable.as_com_ref())),
                    1 => Ok(NativeBorrow::Number(17)),
                    2 => Err(NC_E_DROPPED),
                    _ => Ok(NativeBorrow::Missing),
                }
            })
        }

        fn visit_borrow<R>(
            &self,
            mode: u32,
            callback: impl for<'borrow> FnOnce(ComResult<ComResult<ComRef<'borrow, INativeValueAbi>, i32>, NcStatus>) -> R,
        ) -> R {
            match mode {
                0 => callback(ComResult::Ok(ComResult::Ok(self.stable.as_com_ref()))),
                2 => callback(ComResult::Err(NC_E_DROPPED)),
                _ => callback(ComResult::Ok(ComResult::Err(17))),
            }
        }
    }

    /// A uniquely owned target with ordinary mutable receiver access.
    #[com_object(interfaces(INativeBoxedActions), ownership = exclusive)]
    struct BoxedActions {
        /// The advertised optional value.
        value: Option<ComArc<INativeValueAbi>>,
        /// The exposed child borrow depends on this owner.
        child: Option<ComBox<INativeBoxedActionsAbi>>,
    }

    impl INativeBoxedActions for BoxedActions {
        fn find(&self) -> ComOption<ComArc<INativeValueAbi>> {
            self.value.clone().into()
        }

        fn invalidate(&mut self) {
            self.value = None;
        }

        fn child(&self) -> neocogi_com_sdk::ComResult<ComRef<'_, INativeBoxedActionsAbi>, NcStatus> {
            self.child.as_ref().map(ComBox::as_com_ref).ok_or(NC_E_DROPPED).into()
        }

        fn child_mut(&mut self) -> neocogi_com_sdk::ComResult<ComMut<'_, INativeBoxedActionsAbi>, NcStatus> {
            self.child.as_mut().map(ComBox::as_com_mut).ok_or(NC_E_DROPPED).into()
        }

        fn visit_child<R>(&mut self, callback: impl for<'borrow> FnOnce(ComOption<ComMut<'borrow, INativeBoxedActionsAbi>>) -> R) -> R {
            callback(self.child.as_mut().map(ComBox::as_com_mut).into())
        }

        fn replace_child(&mut self, child: ComBox<INativeBoxedActionsAbi>, position: u32) -> neocogi_com_sdk::ComResult<(), NcStatus> {
            neocogi_com_sdk::ComResult::from_fn(|| {
                if position != 7 {
                    return Err(NC_E_INVALID_ARG);
                }
                self.child = Some(child);
                Ok(())
            })
        }

        fn access(&mut self, mode: u32) -> neocogi_com_sdk::ComResult<NativeAccess<'_>, NcStatus> {
            neocogi_com_sdk::ComResult::from_fn(|| {
                match mode {
                    0 => Ok(NativeAccess::Read(self.value.as_ref().ok_or(NC_E_DROPPED)?.as_com_ref())),
                    1 => Ok(NativeAccess::Edit(self.child.as_mut().ok_or(NC_E_DROPPED)?.as_com_mut())),
                    2 => Ok(NativeAccess::Own(self.value.as_ref().ok_or(NC_E_DROPPED)?.clone())),
                    _ => Err(NC_E_DROPPED),
                }
            })
        }
    }

    #[test]
    fn guarded_visit_rejects_only_replacement_of_the_borrowed_field() {
        let receiver = capability();
        let alias = receiver.clone();
        let observed = INativeCapabilityAbi::with_observed(receiver.as_com_ref(), 0, |borrow| {
            assert_eq!(alias.invalidate(), ComResult::Err(NC_E_BUSY));
            assert_eq!(rust_option(alias.stable(0).into_result().unwrap()).unwrap().value(), 42);
            rust_option(borrow).unwrap().value()
        });
        assert_eq!(observed, ComResult::Ok(42));
        alias.invalidate().into_result().unwrap();
        assert!(matches!(receiver.find(0).into_result().unwrap(), ComOption::None));
    }

    unsafe extern "C" {
        fn nc_c_checked_choice(object: *mut c_void, mode: u32, out: *mut neocogi_com_sdk::ValueResult<<NativeChoice as ComValue>::AbiRepr, NcStatus>);
        fn nc_c_copied_choice(object: *mut c_void, mode: u32, out: *mut <NativeChoice as ComValue>::AbiRepr);
        fn nc_c_matches_tagged_owner_layout(size: usize, align: usize, payload: usize, owner: usize) -> core::ffi::c_int;
        fn nc_c_matches_callable_slot_layout(size: usize, align: usize, object_offset: usize, table_offset: usize) -> core::ffi::c_int;
        fn nc_c_exercise_callable_slots(source: ComRaw<INativeCapabilityAbi>, thread: extern "C" fn() -> *const c_void) -> i32;
        fn nc_c_exercise_boxed_borrow_slots(
            source: ComRaw<INativeCapabilityAbi>,
            root: ComRaw<INativeBoxedActionsAbi>,
            thread: extern "C" fn() -> *const c_void,
        ) -> i32;
        fn nc_c_exercise_mixed_result(receiver: ComRaw<INativeBoxedActionsAbi>) -> i32;
        fn nc_c_move_boxed_child(root: ComRaw<INativeBoxedActionsAbi>, child: ComBox<INativeBoxedActionsAbi>) -> NcStatus;
        fn nc_c_adverse_optional_result(object: *mut c_void, mode: u32, out: *mut neocogi_com_sdk::ValueResult<OptionalValueOwner, NcStatus>);
        fn nc_c_scoped_result(
            object: *mut c_void,
            mode: u32,
            context: *mut c_void,
            callback: NcScopedCallback<neocogi_com_sdk::ValueResult<OptionalValueBorrow, NcStatus>>,
        ) -> NcStatus;
    }

    thread_local! {
        static NATIVE_THREAD: Cell<u8> = const { Cell::new(0) };
        static OWNED_REJECTIONS: Cell<u32> = const { Cell::new(0) };
    }

    /// Returns an identity C can compare on every platform without a native thread API.
    extern "C" fn native_thread() -> *const c_void {
        NATIVE_THREAD.with(|thread| thread.as_ptr().cast())
    }

    /// Uses the stable live borrow source for a successful present result.
    unsafe extern "C" fn native_borrowed_result(object: *mut c_void, mode: u32, out: *mut neocogi_com_sdk::ValueResult<OptionalValueBorrow, NcStatus>) {
        if mode == 2 {
            // SAFETY: the caller grants one fresh result slot on every path.
            unsafe { out.write(neocogi_com_sdk::ValueResult::err(NC_E_DROPPED)) };
            return;
        }
        let borrow = if mode == 6 {
            // SAFETY: This table is paired with a live Capability receiver.
            Some(unsafe { ComRef::from_raw(nc_rust_optional_borrow(object)) })
        } else {
            None
        };
        // SAFETY: The caller provides aligned writable pair storage. The stable
        // field keeps the present borrow live for the full receiver borrow.
        unsafe { out.write(neocogi_com_sdk::ValueResult::ok(OptionalValueBorrow::__nc_encode(borrow.into()).unwrap())) };
    }

    /// Provides the exact stable field used by C for its fixture responses.
    ///
    /// # Safety
    ///
    /// C calls this only with the live Capability receiver, without keeping the
    /// raw pair beyond that receiver's borrow. The pair transfers no ownership.
    #[unsafe(no_mangle)]
    unsafe extern "C" fn nc_rust_optional_borrow(object: *mut c_void) -> ComRaw<INativeValueAbi> {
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
        fn value(&self) -> i32 {
            42
        }
    }
    impl Drop for StaleValue {
        fn drop(&mut self) {
            OWNED_REJECTIONS.with(|count| count.set(count.get() + 1));
        }
    }

    const STALE_VALUE_DIGEST: [u8; 32] = {
        // SAFETY: The generated digest addresses permanent initialized bytes.
        let mut digest = unsafe { *INativeValueAbi::INTERFACE_ID.abi_signature.as_digest().unwrap() };
        digest[31] ^= 1;
        digest
    };
    static STALE_VALUE_ID: neocogi_com_sdk::NcInterfaceId =
        neocogi_com_sdk::NcInterfaceId::new(INativeValueAbi::INTERFACE_ID.iid, neocogi_com_sdk::NcAbiDigest::from_static(&STALE_VALUE_DIGEST));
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

    /// Keeps the allocation and its shared lifecycle while selecting native C
    /// implementations for the optional and scoped result slots.
    static FOREIGN: INativeCapabilityVTable = INativeCapabilityVTable {
        find: nc_c_adverse_optional_result,
        load: nc_c_adverse_optional_result,
        observed: nc_c_scoped_result,
        stable: native_borrowed_result,
        direct_borrow: native_borrowed_result,
        ..INativeCapabilityVtblFor::<Capability>::VTABLE
    };

    /// Both generated projections decode wires from one C implementation.
    static FOREIGN_CHOICE: INativeChoiceVTable = INativeChoiceVTable {
        copied: nc_c_copied_choice,
        checked_copied: nc_c_checked_choice,
        ..INativeChoiceVtblFor::<Choice>::VTABLE
    };

    /// Constructs an exact live Rust-backed receiver independently of the C table.
    fn capability() -> ComArc<INativeCapabilityAbi> {
        let value = ComArc::<INativeValueAbi>::new(NativeValue { value: 42 });
        ComArc::new(Capability {
            value: RefCell::new(Some(value.clone())),
            stable: value,
        })
    }

    /// Gives the native caller one child whose value can be invalidated through a returned borrow.
    fn boxed_actions(value: ComArc<INativeValueAbi>) -> ComBox<INativeBoxedActionsAbi> {
        let child = ComBox::new(BoxedActions { value: Some(value), child: None });
        ComBox::new(BoxedActions { value: None, child: Some(child) })
    }

    #[test]
    fn native_c_consumes_owned_optional_and_scoped_slots() {
        use core::mem::{align_of, offset_of, size_of};

        type Borrow = ComRaw<INativeValueAbi>;
        type Owner = NcRawSharedOwner<INativeValueAbi>;
        let object_offset = offset_of!(Borrow, object);
        let table_offset = offset_of!(Borrow, vtable);
        assert_eq!(size_of::<Owner>(), size_of::<Borrow>());
        assert_eq!(align_of::<Owner>(), align_of::<Borrow>());
        assert_eq!(offset_of!(Owner, view), 0);
        // SAFETY: The C checker receives plain size and offset values.
        assert_eq!(
            unsafe { nc_c_matches_callable_slot_layout(size_of::<Borrow>(), align_of::<Borrow>(), object_offset, table_offset) },
            1
        );
        type OwnerResult = neocogi_com_sdk::ValueResult<OptionalValueOwner, NcStatus>;
        // SAFETY: C compares numeric layout properties without dereferencing a slot.
        let layout = unsafe {
            nc_c_matches_tagged_owner_layout(
                size_of::<OwnerResult>(),
                align_of::<OwnerResult>(),
                offset_of!(OwnerResult, payload),
                offset_of!(OwnerResult, payload) + offset_of!(OptionalValueOwner, payload),
            )
        };
        assert_eq!(layout, 1);
        let receiver = capability();
        let mut root = boxed_actions(rust_option(receiver.find(0).into_result().unwrap()).unwrap());
        let borrow = root.as_com_mut();
        // SAFETY: the C fixture borrows the live shared and exclusive receivers,
        // calls the exact slots, and uses each child only within its providing borrow.
        assert_eq!(
            unsafe { nc_c_exercise_boxed_borrow_slots(receiver.as_raw(), borrow.as_raw(), native_thread) },
            0
        );
        // SAFETY: The exact receiver and all its borrow sources outlive the C call.
        assert_eq!(unsafe { nc_c_exercise_callable_slots(receiver.as_raw(), native_thread) }, 0);
        assert!(matches!(receiver.find(0).into_result().unwrap(), ComOption::None));

        let value = ComArc::new(NativeValue { value: 73 });
        let child = ComBox::<INativeBoxedActionsAbi>::new(BoxedActions { value: Some(value), child: None });
        let identity = child.as_raw();
        // SAFETY: C receives a live exclusive reborrow of the root and an
        // independent sole child owner. Its exact slot transfers that owner.
        let status = unsafe { nc_c_move_boxed_child(root.as_com_mut().as_raw(), child) };
        assert_eq!(status, neocogi_com_sdk::NC_OK);
        let child = root.child().into_result().unwrap();
        assert_eq!(child.as_raw(), identity);
        assert_eq!(rust_option(child.find()).unwrap().value(), 73);
    }

    #[test]
    fn native_c_checks_each_access_mode_and_releases_the_owned_case() {
        let mut receiver = ComBox::<INativeBoxedActionsAbi>::new(BoxedActions {
            value: Some(ComArc::new(NativeValue { value: 73 })),
            child: Some(ComBox::new(BoxedActions { value: None, child: None })),
        });
        // SAFETY: C uses each returned child only before the next receiver call.
        assert_eq!(unsafe { nc_c_exercise_mixed_result(receiver.as_com_mut().as_raw()) }, 0);
        let NativeAccess::Own(owner) = receiver.access(2).into_result().unwrap() else { panic!("expected a shared owner") };
        drop(receiver);
        assert_eq!(owner.value(), 73);
    }

    #[test]
    fn generated_callers_validate_native_c_result_protocols() {
        let receiver = capability();
        let mut raw = receiver.into_raw();
        raw.view.vtable = &FOREIGN;
        // SAFETY: The shared allocation transfers one reference. This exact
        // table uses the same lifecycle functions and implementation storage.
        let receiver = unsafe { ComArc::<INativeCapabilityAbi>::from_raw(raw) };
        let view = match receiver.find_borrow(0).into_result().unwrap() {
            NativeBorrow::View(view) => view,
            _ => panic!("expected the borrowed variant"),
        };
        assert_eq!(receiver.read_borrow(NativeBorrow::View(view)), ComResult::Ok(42));
        assert_eq!(receiver.read_borrow(NativeBorrow::Number(17)), ComResult::Ok(17));
        assert_eq!(INativeCapabilityAbi::with_visit_borrow(receiver.as_com_ref(), 0, |reply| Result::from(reply).unwrap().value()), ComResult::Ok(42));
        assert_eq!(INativeCapabilityAbi::with_visit_borrow(receiver.as_com_ref(), 1, |reply| Result::from(reply).unwrap_err()), ComResult::Ok(17));
        assert_eq!(INativeCapabilityAbi::with_visit_borrow(receiver.as_com_ref(), 2, |_| panic!("outer failure must not call Rust")), ComResult::Err(NC_E_DROPPED));
        assert!(matches!(receiver.find(0).into_result().unwrap(), ComOption::None));
        assert!(matches!(receiver.load(0).into_result().unwrap(), ComOption::None));
        assert!(matches!(receiver.stable(0).into_result().unwrap(), ComOption::None));
        assert!(matches!(receiver.direct_borrow(0).into_result().unwrap(), ComOption::None));
        for (mode, expected) in [(1, NC_E_POINTER), (2, NC_E_DROPPED), (4, NC_E_POINTER)] {
            assert_eq!(receiver.find(mode).into_result().unwrap_err(), expected);
            assert_eq!(receiver.load(mode).into_result().unwrap_err(), expected);
        }
        assert_eq!(receiver.stable(2).into_result().unwrap_err(), NC_E_DROPPED);
        assert_eq!(receiver.direct_borrow(2).into_result().unwrap_err(), NC_E_DROPPED);
        assert_eq!(receiver.find(5).into_result().unwrap_err(), neocogi_com_sdk::NC_E_INVALID_TAG);
        assert_eq!(rust_option(receiver.find(6).into_result().unwrap()).unwrap().value(), 42);
        let owner = rust_option(receiver.load(6).into_result().unwrap()).unwrap();
        let borrow = rust_option(receiver.stable(6).into_result().unwrap()).unwrap();
        assert_eq!(rust_option(receiver.direct_borrow(6).into_result().unwrap()).unwrap().as_raw(), borrow.as_raw());
        assert_eq!(owner.as_raw(), borrow.as_raw());
        assert_eq!(borrow.value(), 42);
        // SAFETY: into_raw transfers the one returned credit. The two
        // receiver fields still own the allocation.
        assert_eq!(unsafe { neocogi_com_sdk::testing::release_shared(owner.into_raw()) }, 2);
        OWNED_REJECTIONS.with(|count| count.set(0));
        assert_eq!(receiver.load(3).into_result().unwrap_err(), neocogi_com_sdk::NC_E_ABI_VERSION);
        assert_eq!(OWNED_REJECTIONS.with(Cell::get), 1);
        assert_eq!(receiver.find(3).into_result().unwrap_err(), neocogi_com_sdk::NC_E_ABI_VERSION);
        assert_eq!(OWNED_REJECTIONS.with(Cell::get), 2);

        let mut choice = ComArc::<INativeChoiceAbi>::new(Choice).into_raw();
        choice.view.vtable = &FOREIGN_CHOICE;
        // SAFETY: The table uses the same shared receiver lifecycle and exact
        // interface identity. Each C getter writes only to its wire output.
        let choice = unsafe { ComArc::<INativeChoiceAbi>::from_raw(choice) };
        assert!(matches!(choice.copied(0), NativeChoice::Flag(true)));
        assert!(matches!(choice.checked_copied(0), ComResult::Ok(NativeChoice::Flag(true))));
        // A malformed initialized choice fails in the caller. Only the
        // checked method can deliver the separate application error.
        assert!(std::panic::catch_unwind(std::panic::AssertUnwindSafe(|| choice.copied(1))).is_err());
        assert!(matches!(choice.checked_copied(1), ComResult::Err(NC_E_INVALID_TAG)));
        assert!(matches!(choice.checked_copied(2), ComResult::Err(NC_E_DROPPED)));
        assert!(matches!(choice.checked_copied(3), ComResult::Err(neocogi_com_sdk::NC_OK)));
        assert!(matches!(choice.checked_copied(4), ComResult::Err(NC_E_INVALID_TAG)));
        assert_eq!(rust_option(receiver.find(0).into_result().unwrap()).map(|owner| owner.value()), None);
        assert_eq!(receiver.read(ComOption::None).into_result().unwrap(), -1);
        fn unexpected_callback(_: ComOption<ComRef<'_, INativeValueAbi>>) {
            panic!("invalid native delivery must skip the Rust callback");
        }
        assert_eq!(
            INativeCapabilityAbi::with_observed(receiver.as_com_ref(), 0, |view| {
                assert!(matches!(view, ComOption::None));
                receiver.read(ComOption::None).into_result().unwrap()
            }),
            ComResult::Ok(-1)
        );
        assert_eq!(
            INativeCapabilityAbi::with_observed(receiver.as_com_ref(), 2, unexpected_callback),
            ComResult::Err(NC_E_DROPPED)
        );
        // The native callback delivered an application error. No borrow reaches Rust.
        assert_eq!(
            INativeCapabilityAbi::with_observed(receiver.as_com_ref(), 6, unexpected_callback),
            ComResult::Err(NC_E_DROPPED)
        );
        assert_eq!(
            INativeCapabilityAbi::with_observed(receiver.as_com_ref(), 5, unexpected_callback),
            ComResult::Err(neocogi_com_sdk::NC_E_INVALID_TAG),
        );
        assert_eq!(
            INativeCapabilityAbi::with_observed(receiver.as_com_ref(), 7, |borrow| rust_option(borrow).unwrap().value()),
            ComResult::Ok(42)
        );
    }
}

#[cfg(test)]
mod owner_borrows {
    use super::*;
    use core::ffi::c_void;
    use neocogi_com_sdk::{BoxBorrow, ComBox, ComRaw, NcRawBoxedBorrow, NcRawSharedBorrow, NcSharedWeakRaw, SharedBorrow, WeakBorrow};

    #[com_object(interfaces(INativeValue), ownership = exclusive)]
    struct BoxedValue(i32);

    impl INativeValue for BoxedValue {
        fn value(&self) -> i32 {
            self.0
        }
    }

    #[com_object(interfaces(INativeOwnerBorrows))]
    struct Receiver;

    impl INativeOwnerBorrows for Receiver {
        fn read(
            &self,
            shared: SharedBorrow<'_, INativeValueAbi>,
            weak: WeakBorrow<'_, INativeValueAbi>,
            boxed: BoxBorrow<'_, INativeValueAbi>,
        ) -> neocogi_com_sdk::ComResult<i32, NcStatus> {
            neocogi_com_sdk::ComResult::from_fn(|| {
                let expired = weak.try_query::<INativeValueAbi>()?.upgrade()?.is_none();
                Ok(shared.try_retain()?.value() + boxed.as_com_ref().value() + if expired { 100 } else { 0 })
            })
        }
    }

    /// Invalid borrowed inputs are reported in the same checked result slot.
    type ReadSlot = unsafe extern "C" fn(
        *mut c_void,
        NcRawSharedBorrow<INativeValueAbi>,
        NcSharedWeakRaw,
        NcRawBoxedBorrow<INativeValueAbi>,
        *mut neocogi_com_sdk::ValueResult<i32, NcStatus>,
    );

    unsafe extern "C" {
        fn nc_c_exercise_owner_borrows(
            receiver: ComRaw<INativeOwnerBorrowsAbi>,
            shared: NcRawSharedBorrow<INativeValueAbi>,
            weak: NcSharedWeakRaw,
            boxed: NcRawBoxedBorrow<INativeValueAbi>,
            call: ReadSlot,
        ) -> i32;
    }

    #[test]
    fn native_c_calls_all_three_owner_borrow_slots() {
        let receiver = ComArc::<INativeOwnerBorrowsAbi>::new(Receiver);
        let shared = ComArc::<INativeValueAbi>::new(NativeValue { value: 7 });
        let expired = ComArc::<INativeValueAbi>::new(NativeValue { value: 5 }).downgrade();
        let boxed = ComBox::<INativeValueAbi>::new(BoxedValue(11));
        let raw = receiver.as_raw();
        // SAFETY: genuine owners keep all backing live through the C call. Each
        // malformed case supplies an absent pair or weak token and valid output.
        assert_eq!(
            unsafe {
                nc_c_exercise_owner_borrows(
                    raw,
                    shared.as_raw_shared_borrow(),
                    expired.as_raw(),
                    BoxBorrow::from_box(&boxed).as_raw(),
                    (*raw.vtable).read,
                )
            },
            1
        );
    }
}
