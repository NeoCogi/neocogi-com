#[allow(unused_imports, unused_macros)]
mod test_contracts {
    include!(concat!(env!("OUT_DIR"), "/test_contracts.rs"));
}
extern crate self as example_bindings;
/// Locally generated protocol and delivery helpers for this final test owner.
pub mod example {
    include!(env!("IDL_EXAMPLE_BINDINGS"));
    include!(concat!(env!("OUT_DIR"), "/example_helpers.rs"));
}
// Generated factory registration and acquisition through the selected final runtime.
extern crate self as fixture_factory_plugin_runtime;
test_contracts::factory_plugin_runtime!();

use neocogi_com_sdk::{ComResult, ComArc, ComRef, ComStringExt, INcStringAbi, NcString, NcStatus, com_object, guid_from_qualified_name};
use std::cell::{Cell, RefCell};
use neocogi_com_sdk::NC_E_BUSY;
use crate::example::{ExampleFactory, ExampleFactoryAbi, ExampleObject, ExampleObjectAbi, Extent, IMeasured};

/// Private mutable implementation of the constructor-free IDL class.
#[com_object(example::ExampleObject, persist = false)]
struct ExampleObjectImplementation {
    /// Current dimensions returned by both callable projections.
    extent: Cell<Extent>,
    /// The constructor supplies the sole receiver, retained as private producer state.
    events: example::notifications::ExtentDelivery,
    /// Shared setters replace the caption independently of persisted dimensions.
    /// Borrow the field only for replacement or retaining a snapshot.
    caption: RefCell<Option<ComArc<INcStringAbi>>>,
}

impl IMeasured for ExampleObjectImplementation {
    /// Returns a copy of the object's current dimensions.
    fn extent(&self) -> Extent {
        self.extent.get()
    }
    /// Emits a fresh checked prefix using the same contract as the independent plugin.
    fn reports(&self, mut output: neocogi_com_sdk::NcOutputWriter<'_, example::ExtentReport>) -> ComResult<u32, NcStatus> {
        ComResult::from_fn(|| {
            use crate::example::ExtentReport;
            if output.capacity() >= 2 {
                output.extend_from_slice(&[ExtentReport::Current { extent: self.extent.get(), usable: true }, ExtentReport::Empty])?;
            }
            Ok(2)
        })
    }
}

impl ExampleObject for ExampleObjectImplementation {
    /// Retain a snapshot while the field is stable. Release the field borrow
    /// before returning the owner to code that may replace the caption.
    fn caption(&self) -> ComResult<neocogi_com_sdk::ComOption<ComArc<INcStringAbi>>, NcStatus> {
        ComResult::from_fn(|| {
            let field = self.caption.try_borrow().map_err(|_| NC_E_BUSY)?;
            Ok(field.as_ref().map(ComArc::try_clone).transpose()?.into())
        })
    }

    /// Copies a caption through the read-only interface into private storage.
    fn set_caption(&self, caption: neocogi_com_sdk::ComOption<ComRef<'_, INcStringAbi>>) -> ComResult<(), NcStatus> {
        ComResult::from_fn(|| {
            let caption = Option::<ComRef<'_, INcStringAbi>>::from(caption).map(|text| text.to_string()).transpose()?.map(|text| NcString::from_utf8_str(&text));
            let old = std::mem::replace(&mut *self.caption.try_borrow_mut().map_err(|_| NC_E_BUSY)?, caption);
            drop(old);
            Ok(())
        })
    }

    fn layout_info(
        &self,
        mut has_area: neocogi_com_sdk::NcOutputWriter<'_, bool>,
        mut orientation: neocogi_com_sdk::NcOutputWriter<'_, bool>,
    ) -> ComResult<neocogi_com_sdk::ComOption<ComArc<INcStringAbi>>, NcStatus> {
        ComResult::from_fn(|| {
            let extent = self.extent.get();
            has_area.push(extent.width != 0 && extent.height != 0)?;
            orientation.extend_from_slice(&[extent.height > extent.width, extent.width > extent.height])?;
            self.caption().into_result()
        })
    }

    /// Publishes dimensions before calling the observer.
    fn resize(&self, extent: Extent) -> ComResult<(), NcStatus> {
        self.extent.set(extent);
        self.events.changed(extent).into()
    }
}

/// Stateless plugin root that owns object construction policy.
#[com_object(example::ExampleFactory)]
struct ExampleFactoryImplementation;

impl ExampleFactory for ExampleFactoryImplementation {
    /// Creates one object directly without a runtime class registry lookup.
    fn create(&self, extent: Extent, events: neocogi_com_sdk::NcValueRef<'_, example::ExtentBinding>) -> ComResult<ComArc<ExampleObjectAbi>, NcStatus> {
        ComResult::from_fn(|| {
            example::notifications::ExtentDelivery::build(events.to_owned()?, |events| {
                ComArc::new(ExampleObjectImplementation {
                    extent: Cell::new(extent),
                    events,
                    caption: RefCell::new(None),
                })
            })
        })
    }
}

/// Acquires one owned root; object construction remains on its typed methods.
#[neocogi_com_sdk::plugin(name = "nc.tests.generated_factory_plugin", version = "1.0.0")]
fn acquire_root(_runtime: ::neocogi_com_sdk::RuntimeHandle) -> Result<neocogi_com_sdk::ComArc<example::ExampleFactoryAbi>, neocogi_com_sdk::NcStatus> {
    Ok(ComArc::new(ExampleFactoryImplementation))
}

/// An observer can use the published source and reenter after the extent commits.
#[test]
fn observed_factory_wires_source_before_publication() {
    use neocogi_com_sdk::{NC_E_INVALID_ARG, NcValueRef, ComWeak};
    use std::rc::Rc;

    #[com_object(example::IExtentObserver)]
    struct Observer {
        #[com_persist(skip)]
        source: Rc<RefCell<Option<ComWeak<ExampleObjectAbi>>>>,
        #[com_persist(skip)]
        deliveries: Rc<Cell<u32>>,
    }

    impl example::IExtentObserver for Observer {
        fn changed(&self, event: NcValueRef<'_, example::ExtentNotification>) -> ComResult<(), NcStatus> {
            ComResult::from_fn(|| {
                let event = event.to_owned()?;
                let source = event.source.upgrade()?.expect("resize retains its source");
                assert_eq!(source.extent(), event.extent);
                let deliveries = self.deliveries.get();
                self.deliveries.set(deliveries + 1);
                if deliveries == 0 {
                    assert!(self.source.replace(Some(event.source)).is_none());
                    source.resize(event.extent).into_result()?;
                    return Err(NC_E_INVALID_ARG);
                }
                Ok(())
            })
        }
    }

    let source = Rc::new(RefCell::new(None));
    let deliveries = Rc::new(Cell::new(0));
    let observer = ComArc::new(Observer { source: source.clone(), deliveries: deliveries.clone() });
    let binding = example::ExtentBinding::Observed(observer);
    let factory = ComArc::<ExampleFactoryAbi>::new(ExampleFactoryImplementation);
    let object = factory.create(Extent { width: 1, height: 1 }, NcValueRef::new(&binding).unwrap()).into_result().unwrap();
    assert_eq!(deliveries.get(), 0);
    let next = Extent { width: 42, height: 7 };
    assert_eq!(object.resize(next), ComResult::Err(NC_E_INVALID_ARG));
    assert_eq!(deliveries.get(), 2);
    assert_eq!(object.extent(), next);
    let weak = source.take().unwrap();
    assert!(weak.upgrade().unwrap().unwrap().as_com_ref().same_object(object.as_com_ref()));
    drop(object);
    assert!(weak.upgrade().unwrap().is_none());
}

/// Verifies one facade observes registration and typed acquisition through the
/// host-owned registry with both linked and independently compiled implementations.
#[test]
fn generated_contract_factory_acquires_without_a_class_table() {
    let runtime = crate::host_runtime();
    // SAFETY: Macro-generated plugin and linked contract metadata are immutable
    // statics retained by the test executable for the process lifetime.
    let plugin = unsafe { runtime.register_plugin_descriptor(plugin_descriptor()) }.expect("interface plugin registration failed");
    let plugin_id = plugin.plugin_id();
    assert_eq!(plugin_id, guid_from_qualified_name("nc.tests.generated_factory_plugin"));
    let factory = plugin.acquire_root::<ExampleFactoryAbi>().expect("typed root interface acquisition failed");
    let object = factory
        .create(
            Extent { width: 20, height: 10 },
            neocogi_com_sdk::NcValueRef::new(&example::ExtentBinding::Unobserved).unwrap(),
        )
        .into_result().expect("interface object creation failed");
    assert_eq!(object.extent(), Extent { width: 20, height: 10 });
    object.resize(Extent { width: 44, height: 31 }).into_result().expect("resize failed");
    assert_eq!(object.extent(), Extent { width: 44, height: 31 });

    let plugins = runtime.plugins().expect("plugin enumeration failed");
    assert!(plugins.iter().any(|plugin| plugin.plugin_id == plugin_id));
    let info = runtime
        .plugin_info(plugin_id)
        .expect("plugin inspection failed")
        .expect("registered interface plugin missing from inspection");
    assert_eq!(info.qualified_name, "nc.tests.generated_factory_plugin");
    assert_eq!(info.origin, neocogi_com_sdk::PluginOrigin::Static);
}

/// Verifies registered factory metadata inspection and direct acquisition on registered
/// static plugins, without reopening files or requiring caller-supplied root interface IDs.
#[test]
fn complete_plugin_info_and_direct_acquisition_work_without_filesystem_path() {
    use neocogi_com_sdk::{ComInterface, NcGuid};

    let runtime = crate::host_runtime();
    let plugin_id = guid_from_qualified_name("nc.tests.generated_factory_plugin");

    // SAFETY: The static description outlives the process.
    let plugin = unsafe { runtime.register_plugin_descriptor(plugin_descriptor()) }.unwrap();
    assert_eq!(plugin.plugin_id(), plugin_id);

    // Inspect registered factory info without any filesystem path.
    let factory_info = runtime
        .plugin_info(plugin_id)
        .expect("plugin interface inspection failed")
        .expect("registered interface info missing");

    assert_eq!(factory_info.plugin_id, plugin_id);
    assert_eq!(factory_info.factory.interface, ExampleFactoryAbi::INTERFACE_ID);

    // Direct root acquisition without knowing the interface type in advance.
    let root = plugin.acquire_root_erased().expect("direct root acquisition failed");

    // Query IUnknown and the factory interface.
    let factory = root.query::<ExampleFactoryAbi>().expect("root must query ExampleFactoryAbi");
    let object = factory
        .create(
            Extent { width: 10, height: 10 },
            neocogi_com_sdk::NcValueRef::new(&example::ExtentBinding::Unobserved).unwrap(),
        )
        .into_result().expect("interface object creation failed");
    assert_eq!(object.extent(), Extent { width: 10, height: 10 });

    // An arbitrary GUID enters the explicit discovery path.
    let unknown_id = NcGuid::from_fields(0xdeadbeef, 0, 0, [0; 8]);
    assert_eq!(runtime.plugin_info(unknown_id).expect("inspection check"), None);
    assert!(runtime.find_plugin(unknown_id).is_none());
}

/// A plugin may publish a finished service without a construction-role marker.
mod service_root {
    use neocogi_com_sdk::{ComInterface, ComArc, IUnknown, NcStatus, com_object};
    use std::sync::atomic::{AtomicU32, Ordering};

    /// Tracks initialization separately from metadata inspection.
    static ACQUIRED: AtomicU32 = AtomicU32::new(0);
    /// Counts owners released after real calls through the acquired ABI.
    static DROPPED: AtomicU32 = AtomicU32::new(0);

    #[allow(unused_imports)]
    pub use fixture_factory_plugin_runtime::{
        ServiceRootIServiceAbi as IServiceAbi, ServiceRootIServiceVTable as IServiceVTable, ServiceRootIServiceVtblFor as IServiceVtblFor,
        ServiceRootIServiceWrapper as IServiceWrapper, ServiceRootIService as IService,
    };

    #[com_object(IService)]
    /// Implementation-private state; no factory implementation association is needed.
    struct Service {
        /// The acquisition sequence owned by this object.
        sequence: u32,
    }

    impl IService for Service {
        fn sequence(&self) -> u32 {
            self.sequence
        }
    }

    impl Drop for Service {
        fn drop(&mut self) {
            DROPPED.fetch_add(1, Ordering::SeqCst);
        }
    }

    #[neocogi_com_sdk::plugin(name = "nc.tests.plugin.service")]
    /// Creates one initialized service with the interface's declared threading.
    fn acquire(_runtime: ::neocogi_com_sdk::RuntimeHandle) -> Result<ComArc<IServiceAbi>, NcStatus> {
        Ok(ComArc::new(Service {
            sequence: ACQUIRED.fetch_add(1, Ordering::SeqCst),
        }))
    }

    /// Registration and discovery leave construction to acquisitions, each
    /// of which owns an independent service with its own sequence.
    #[test]
    fn ordinary_service_root_is_typed_owned_and_shared() {
        let descriptor = plugin_descriptor();
        assert_eq!(descriptor.root_factory, IServiceAbi::INTERFACE_ID);
        assert_eq!(unsafe { descriptor.plugin_version.as_str() }.unwrap(), env!("CARGO_PKG_VERSION"));
        assert_eq!(ACQUIRED.load(Ordering::SeqCst), 0);
        let runtime = crate::host_runtime();
        // SAFETY: the descriptor and implementation code are retained by this executable.
        let plugin = unsafe { runtime.register_plugin_descriptor(descriptor) }.unwrap();
        let copy = plugin;
        assert!(runtime.find_plugin(copy.plugin_id()).is_some());
        assert_eq!(ACQUIRED.load(Ordering::SeqCst), 0);
        let first: ComArc<IServiceAbi> = plugin.acquire_root().unwrap();
        let second = copy.acquire_root::<IServiceAbi>().unwrap();
        assert_eq!(first.sequence(), 0);
        assert_eq!(second.sequence(), 1);
        std::thread::spawn(move || {
            let unknown: ComArc<IUnknown> = second.query().unwrap();
            assert_eq!(second.sequence(), 1);
            assert_eq!(unknown.supports_interface_id(&IServiceAbi::INTERFACE_ID), Ok(()));
        })
        .join()
        .unwrap();
        drop(first);
        assert_eq!(DROPPED.load(Ordering::SeqCst), 2);
        let erased: ComArc<IUnknown> = copy.acquire_root_erased().unwrap();
        // SAFETY: The live erased reference supplies the implementation's IUnknown vtable
        // and its process-lived identity.
        assert_eq!(unsafe { *(*erased.as_raw().vtable).interface_id }, IUnknown::INTERFACE_ID);
        assert_eq!(erased.supports_interface_id(&IServiceAbi::INTERFACE_ID), Ok(()));
        drop(erased);
        assert_eq!(ACQUIRED.load(Ordering::SeqCst), 3);
        assert_eq!(DROPPED.load(Ordering::SeqCst), 3);
    }
}

/// Fallible implementation initialization obeys the tagged result contract.
mod failed_root {
    use neocogi_com_sdk::{ComInterface, ComArc, NcStatus, NC_E_INVALID_ARG, NC_E_POINTER};
    use crate::example::ExampleFactoryAbi;
    use std::sync::atomic::{AtomicU32, Ordering};

    /// Records implementation execution so rejected host admission cannot enter it.
    static CALLED: AtomicU32 = AtomicU32::new(0);

    #[neocogi_com_sdk::plugin(name = "nc.tests.plugin.failure", version = "2.3.4")]
    /// Deliberately misuses a successful status as an error to test normalization.
    fn acquire(_runtime: ::neocogi_com_sdk::RuntimeHandle) -> Result<ComArc<ExampleFactoryAbi>, NcStatus> {
        CALLED.fetch_add(1, Ordering::SeqCst);
        Err(neocogi_com_sdk::NC_OK)
    }

    /// Invalid host access is rejected before implementation code enters, and a
    /// implementation error carrying a success status is normalized.
    #[test]
    fn raw_host_validation_precedes_bootstrap_and_implementation_error_is_normalized() {
        let acquire = plugin_descriptor().acquire.unwrap();
        let expected = ExampleFactoryAbi::INTERFACE_ID;
        // SAFETY: A null host is a supported rejection input, and the expected
        // interface uses its exact immutable signature.
        assert_eq!(unsafe { neocogi_com_sdk::validate_host_api(core::ptr::null()) }, NC_E_POINTER);
        assert_eq!(CALLED.load(Ordering::SeqCst), 0);
        let mut incompatible = *neocogi_com_host::initialize_process();
        incompatible.abi_version += 1;
        // SAFETY: Readable unsupported prefix; all child tables remain static.
        assert_eq!(unsafe { neocogi_com_sdk::validate_host_api(&incompatible) }, neocogi_com_sdk::NC_E_ABI_VERSION);
        assert_eq!(CALLED.load(Ordering::SeqCst), 0);
        // SAFETY: The host tables live for the process, and the expected
        // identity is the root contract advertised by this bootstrap.
        assert_eq!(unsafe { acquire(neocogi_com_host::initialize_process()).try_into_raw_owner(expected) }.unwrap_err(), NC_E_INVALID_ARG);
        assert_eq!(CALLED.load(Ordering::SeqCst), 1);
    }
}

/// Initializes this final test executable's selected host and admits its static tables.
fn host_runtime() -> neocogi_com_sdk::RuntimeHandle {
    // SAFETY: the explicit implementation owns its complete process-lived graph.
    unsafe { neocogi_com_sdk::RuntimeHandle::try_from_host_api(neocogi_com_host::initialize_process()) }.expect("test host API is compatible")
}
