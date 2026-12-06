//! Exercises identical typed construction in dynamic and monolithic hosts.

use neocogi_com_serialization::ncb as binary;
#[path = "../support/notification_channel.rs"]
mod notification_channel;
use neocogi_com_sdk::{
    RuntimeHandle, RegisteredPlugin, ComArc, ComRef, ComStringExt, NcString, IUnknown, NcCopyFromBufferOffset, NcStatus, NC_E_ABI_VERSION, NC_E_BUSY,
    NC_E_INVALID_ARG, guid_from_qualified_name,
};
use neocogi_com_sdk::persistence::{ObjectFactoryRegistry, save_object_tree};
use neocogi_com_sdk::NcValueRef;

#[path = "../support/extent_state.rs"]
mod extent_state;
use extent_state::{ExtentState, PERSISTENT_KIND};
use neocogi_example_com_host::contracts::{ExampleFactoryAbi, ExampleObjectAbi, Extent, ExtentReport, ICompositionFactoryAbi};

/// Registers the selected plugin, acquires its checked factory, and mutates one object.
#[neocogi_com_sdk::com_main]
fn main(runtime: RuntimeHandle) {
    // This example also uses static NCB helpers for typed state. Select that same
    // static serialization implementation explicitly for host persistence.
    // SAFETY: The descriptor and all its code are linked for process lifetime.
    unsafe { runtime.register_plugin_descriptor(neocogi_com_serialization::plugin_descriptor()) }.expect("static serialization registration");
    let plugin = register_plugin(&runtime);
    assert_eq!(plugin.plugin_id(), guid_from_qualified_name("nc.examples.factory_plugin_component"));
    qualify_peer(&runtime);
    // The runtime verifies the complete transitive contract before bootstrap.
    let factory = plugin.acquire_root::<ExampleFactoryAbi>().expect("compatible example factory");
    {
        let compositions = factory.query::<ICompositionFactoryAbi>().unwrap();
        let before = compositions.destroyed_widgets();
        let mut mount = compositions.composition().unwrap();
        {
            let widget = mount.widget();
            assert_eq!(widget.extent(), Extent { width: 8, height: 6 });
        }
        let changed = Extent { width: 13, height: 9 };
        {
            let mut widget = mount.widget_mut();
            widget.as_com_mut().set_extent(changed);
        }
        assert_eq!(mount.widget().extent(), changed);
        assert_eq!(compositions.destroyed_widgets(), before);
        drop(mount);
        assert_eq!(compositions.destroyed_widgets(), before + 1);
    }

    let (queue, messages) = notification_channel::channel();
    let binding = neocogi_example_com_host::contracts::ExtentBinding::Observed(queue.clone());
    let object = factory
        .create(Extent { width: 20, height: 10 }, NcValueRef::new(&binding).unwrap())
        .expect("typed object construction");
    assert_eq!(ExampleObjectAbi::with_caption(object.as_com_ref(), |_| ()), Ok(None));
    let first = NcString::from_utf8_str("initial caption");
    let second = NcString::from_utf8_str("replacement caption");
    object.set_caption(Some(first.as_com_ref())).unwrap();
    let alias = object.clone();
    let caption = ExampleObjectAbi::with_caption(object.as_com_ref(), |caption| {
        // An independent owner can call the implementation, but it cannot replace the
        // caption while the callback holds a shared borrow of the field.
        assert_eq!(alias.set_caption(Some(second.as_com_ref())), Err(NC_E_BUSY));
        assert_eq!(alias.extent(), Ok(Extent { width: 20, height: 10 }));
        caption.to_string().unwrap()
    })
    .unwrap();
    assert_eq!(caption.as_deref(), Some("initial caption"));
    alias.set_caption(Some(second.as_com_ref())).unwrap();
    let caption = ExampleObjectAbi::with_caption(object.as_com_ref(), |caption| caption.to_string().unwrap()).unwrap();
    assert_eq!(caption.as_deref(), Some("replacement caption"));
    alias.set_caption(None).unwrap();
    assert_eq!(ExampleObjectAbi::with_caption(object.as_com_ref(), |_| ()), Ok(None));
    // Exercise optional-owner absence and grouped publication across the loaded image.
    let mut has_area = neocogi_com_sdk::NcOutputBuffer::new();
    let mut orientation = neocogi_com_sdk::NcOutputBuffer::new();
    assert!(object.layout_info(has_area.output(0, 1), orientation.output(0, 2)).unwrap().is_none());
    assert_eq!(has_area.as_slice(), [true]);
    assert_eq!(orientation.as_slice(), [false, true]);
    drop(alias);

    object.resize(Extent { width: 44, height: 31 }).expect("replace dimensions");
    let extent = object.extent().expect("inherited interface call");
    assert_eq!(extent, Extent { width: 44, height: 31 });
    // This assertion runs with independently selected compilers, private-layout
    // randomization, LTO and panic profiles. Native enum layout never crosses COM.
    let mut reports = neocogi_com_sdk::NcOutputBuffer::new();
    assert_eq!(object.reports(reports.output(0, 3)).unwrap(), 2);
    assert_eq!(reports.as_slice(), [ExtentReport::Current { extent, usable: true }, ExtentReport::Empty]);
    assert_eq!(object.reports(reports.output(0, 0)).unwrap(), 2);
    assert!(reports.is_empty(), "a size query must not publish an uninitialized tail");
    let message = messages.try_recv().unwrap();
    let origin = message.source;
    let changed = message.extent;
    assert!(origin.same_object(&object.downgrade()));
    assert_eq!((changed.width, changed.height), (44, 31));
    // A promotion crosses from the host's weak protocol into plugin-owned storage.
    let weak = object.downgrade();
    let promoted = weak.upgrade().unwrap().expect("live plugin object");
    assert_eq!(promoted.extent().unwrap(), extent);
    drop(promoted);
    let saved = save_object_tree(&runtime, &object.query::<IUnknown>().unwrap()).unwrap();
    let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
    registry.register(PERSISTENT_KIND, ComArc::new(PersistenceAdapter { factory, queue })).unwrap();
    let restored = registry.restore_object_tree(&saved).unwrap();
    assert_eq!(save_object_tree(&runtime, &restored).unwrap(), saved);
    restored.query::<ExampleObjectAbi>().unwrap().resize(Extent { width: 45, height: 32 }).unwrap();
    let message = messages.try_recv().unwrap();
    let origin = message.source;
    let changed = message.extent;
    assert!(origin.same_object(&restored.downgrade()));
    assert_eq!((changed.width, changed.height), (45, 32));
    // No queued origin or persistent recipe is allowed to keep either object alive.
    // These assertions execute in release/abort builds too, unlike debug_assert.
    drop(object);
    assert!(weak.upgrade().unwrap().is_none(), "final release must destroy the plugin value");
    drop(restored);
    assert!(origin.upgrade().unwrap().is_none(), "queued weak origin must expire");
    println!("factory object: {} x {}", extent.width, extent.height);
}

/// Registers the sample implementation linked into this executable.
#[cfg(feature = "monolith")]
fn register_plugin(runtime: &RuntimeHandle) -> RegisteredPlugin {
    // SAFETY: Both the descriptor and its code are linked into this process.
    unsafe { runtime.register_plugin_descriptor(nc_example_com::plugin_descriptor()) }.expect("static plugin registration")
}

/// Loads the trusted sample plugin supplied as the executable's first argument.
#[cfg(not(feature = "monolith"))]
fn register_plugin(runtime: &RuntimeHandle) -> RegisteredPlugin {
    let path = std::env::args_os().nth(1).expect("usage: neocogi-example-com PATH_TO_PLUGIN");
    // SAFETY: This demonstration accepts its own trusted build artifact. The
    // runtime retains the mapping while any factory or object can reference it.
    unsafe { runtime.load_plugin_library(std::path::Path::new(&path)) }
}

/// An optional second native implementation proves supplied access reaches one owner.
/// It is built independently by qualification, never linked into this host.
#[cfg(not(feature = "monolith"))]
fn qualify_peer(runtime: &RuntimeHandle) {
    let Some(path) = std::env::args_os().nth(2) else { return };
    let initial = runtime.plugins().unwrap().len();
    // SAFETY: qualification supplies its own trusted independently compiled DLL.
    let peer = unsafe { runtime.load_plugin_library(std::path::PathBuf::from(path)) };
    let before = runtime.plugins().unwrap();
    assert_eq!(before.len(), initial + 1);
    assert_eq!(
        runtime.plugin_info(peer.plugin_id()).unwrap().unwrap().dependencies,
        [guid_from_qualified_name("nc.examples.factory_plugin_component")]
    );
    let marker = guid_from_qualified_name("nc.tests.registry-peer.marker");
    assert!(runtime.plugin_info(marker).unwrap().is_none(), "metadata discovery must not acquire B");
    let root = peer.acquire_root::<ExampleFactoryAbi>().unwrap();
    assert!(runtime.plugin_info(marker).unwrap().is_some(), "B's mutation must be visible to the host");
    assert_eq!(runtime.plugins().unwrap().len(), initial + 2);
    let state = runtime.plugins().unwrap();
    drop(peer.acquire_root::<ExampleFactoryAbi>().unwrap());
    assert_eq!(runtime.plugins().unwrap(), state, "repeated B acquisition reuses one marker");
    // SAFETY: this conflicting descriptor is process-lived in this executable.
    assert_eq!(
        unsafe { runtime.register_plugin_descriptor(conflict::plugin_descriptor()) }.map(|_| ()),
        Err(NC_E_INVALID_ARG)
    );
    assert_eq!(runtime.plugins().unwrap(), state, "a conflict must preserve the shared catalog");
    drop(root);
}

/// Static execution has no separately built peer or native loader requirement.
#[cfg(feature = "monolith")]
fn qualify_peer(_runtime: &RuntimeHandle) {}

/// Same valid identity in different static storage must conflict with plugin A.
#[cfg(not(feature = "monolith"))]
mod conflict {
    #[neocogi_com_sdk::plugin(name = "nc.examples.factory_plugin_component")]
    fn acquire(
        _runtime: neocogi_com_sdk::RuntimeHandle,
    ) -> Result<neocogi_com_sdk::ComArc<neocogi_example_com_host::contracts::ExampleFactoryAbi>, neocogi_com_sdk::NcStatus> {
        panic!("conflicting metadata must never be acquired")
    }
}

/// Adapts an existing typed factory without changing its construction ABI.
#[neocogi_com_sdk::com_object(interfaces(neocogi_com_sdk::persistence::ObjectFactory))]
struct PersistenceAdapter {
    /// In shared mode this is a checked factory in the separately loaded plugin.
    factory: ComArc<ExampleFactoryAbi>,
    /// Same application queue is shared by ordinary and restored objects.
    /// Live routing state is supplied separately from persisted dimensions.
    queue: ComArc<neocogi_example_com_host::contracts::IExtentObserverAbi>,
}
/// Validates the explicitly supported schema before invoking plugin construction.
fn decode(version: u32, state: NcCopyFromBufferOffset<'_, u8>, children: u32) -> Result<ExtentState, NcStatus> {
    if version != 1 {
        return Err(NC_E_ABI_VERSION);
    }
    if state.offset() != 0 || children != 0 {
        return Err(NC_E_INVALID_ARG);
    }
    binary::from_slice(state.as_slice()).map_err(|_| NC_E_INVALID_ARG)
}
impl neocogi_com_sdk::persistence::ObjectFactory for PersistenceAdapter {
    /// Preflight has no construction side effects.
    fn validate(&self, version: u32, state: NcCopyFromBufferOffset<'_, u8>, children: u32) -> Result<(), NcStatus> {
        decode(version, state, children).map(|_| ())
    }
    /// Binary and ordinary construction share the same implementation constructor.
    fn restore(
        &self,
        version: u32,
        state: NcCopyFromBufferOffset<'_, u8>,
        children: ComRef<'_, neocogi_com_sdk::persistence::IObjectChildrenAbi>,
    ) -> Result<ComArc<IUnknown>, NcStatus> {
        let state = decode(version, state, children.count()?)?;
        let binding = neocogi_example_com_host::contracts::ExtentBinding::Observed(self.queue.clone());
        self.factory
            .create(Extent { width: state.width, height: state.height }, NcValueRef::new(&binding)?)?
            .query()
    }
}
