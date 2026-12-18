//! Exercises identical typed construction in dynamic and monolithic hosts.

#[path = "../support/notification_channel.rs"]
mod notification_channel;
use neocogi_com_sdk::{ComResult, RuntimeHandle, RegisteredPlugin, ComStringExt, NcString, IUnknown, NcCopyFromBufferOffset, NC_E_BUSY, guid_from_qualified_name};
use neocogi_com_sdk::persistence::{GraphLimits, ObjectFactoryRegistry, restore_arc_with_context, save_arc};
use neocogi_com_sdk::serialization::{Format, ISerializationPluginAbi, Limits};
use neocogi_com_sdk::NcValueRef;

use neocogi_example_com_host::contracts::{ExampleFactoryAbi, ExampleObjectAbi, Extent, ExtentReport, ICompositionFactoryAbi};

/// Registers the selected plugin, acquires its checked factory, and mutates one object.
#[neocogi_com_sdk::com_main]
fn main(runtime: RuntimeHandle) {
    // SAFETY: The descriptor and all its code are linked for process lifetime.
    let formats = unsafe { runtime.register_plugin_descriptor(neocogi_com_serialization::plugin_descriptor()) }
        .expect("static serialization registration")
        .acquire_root::<ISerializationPluginAbi>()
        .unwrap();
    let plugin = register_plugin(&runtime);
    assert_eq!(plugin.plugin_id(), guid_from_qualified_name("nc.examples.factory_plugin_component"));
    qualify_peer(&runtime);
    // The runtime verifies the complete transitive contract before bootstrap.
    let factory = plugin.acquire_root::<ExampleFactoryAbi>().expect("compatible example factory");
    {
        let compositions = factory.query::<ICompositionFactoryAbi>().unwrap();
        let before = compositions.destroyed_widgets();
        let mut mount = compositions.composition();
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
        .into_result()
        .expect("typed object construction");
    assert_eq!(
        ExampleObjectAbi::with_caption(object.as_com_ref(), |caption| assert!(matches!(caption, neocogi_com_sdk::ComOption::None))),
        ComResult::Ok(())
    );
    let first = NcString::from_utf8_str("initial caption");
    let replacement = "Café — 冬";
    let second = NcString::from_utf8_str(replacement);
    object.set_caption(neocogi_com_sdk::ComOption::Some(first.as_com_ref())).into_result().unwrap();
    let alias = object.clone();
    let caption = ExampleObjectAbi::with_caption(object.as_com_ref(), |caption| {
        // An independent owner can call the implementation, but it cannot replace the
        // caption while the callback holds a shared borrow of the field.
        assert_eq!(
            alias.set_caption(neocogi_com_sdk::ComOption::Some(second.as_com_ref())),
            ComResult::Err(NC_E_BUSY)
        );
        assert_eq!(alias.extent(), Extent { width: 20, height: 10 });
        Option::<neocogi_com_sdk::ComRef<'_, neocogi_com_sdk::INcStringAbi>>::from(caption)
            .unwrap()
            .to_string()
            .unwrap()
    })
    .into_result()
    .unwrap();
    assert_eq!(caption, "initial caption");
    alias.set_caption(neocogi_com_sdk::ComOption::Some(second.as_com_ref())).into_result().unwrap();
    let caption = ExampleObjectAbi::with_caption(object.as_com_ref(), |caption| {
        Option::<neocogi_com_sdk::ComRef<'_, neocogi_com_sdk::INcStringAbi>>::from(caption)
            .unwrap()
            .to_string()
            .unwrap()
    })
    .into_result()
    .unwrap();
    assert_eq!(caption, replacement);
    alias.set_caption(neocogi_com_sdk::ComOption::None).into_result().unwrap();
    assert_eq!(
        ExampleObjectAbi::with_caption(object.as_com_ref(), |caption| assert!(matches!(caption, neocogi_com_sdk::ComOption::None))),
        ComResult::Ok(())
    );
    // Exercise optional-owner absence and grouped publication across the loaded image.
    let mut has_area = neocogi_com_sdk::NcOutputBuffer::new();
    let mut orientation = neocogi_com_sdk::NcOutputBuffer::new();
    assert!(matches!(
        object.layout_info(has_area.output(0, 1), orientation.output(0, 2)),
        ComResult::Ok(neocogi_com_sdk::ComOption::None)
    ));
    assert_eq!(has_area.as_slice(), [true]);
    assert_eq!(orientation.as_slice(), [false, true]);
    drop(alias);

    object.resize(Extent { width: 44, height: 31 }).into_result().expect("replace dimensions");
    let extent = object.extent();
    assert_eq!(extent, Extent { width: 44, height: 31 });
    // This assertion runs with independently selected compilers, private-layout
    // randomization, LTO and panic profiles. Native enum layout never crosses COM.
    let mut reports = neocogi_com_sdk::NcOutputBuffer::new();
    assert_eq!(object.reports(reports.output(0, 3)).into_result().unwrap(), 2);
    assert_eq!(reports.as_slice(), [ExtentReport::Current { extent, usable: true }, ExtentReport::Empty]);
    assert_eq!(object.reports(reports.output(0, 0)).into_result().unwrap(), 2);
    assert!(reports.is_empty(), "a size query must not publish an uninitialized tail");
    let message = messages.try_recv().unwrap();
    let origin = message.source;
    let changed = message.extent;
    assert!(origin.same_object(&object.downgrade()));
    assert_eq!((changed.width, changed.height), (44, 31));
    // A promotion crosses from the host's weak protocol into plugin-owned storage.
    let weak = object.downgrade();
    let promoted = weak.upgrade().unwrap().expect("live plugin object");
    assert_eq!(promoted.extent(), extent);
    drop(promoted);
    let mut registry = ObjectFactoryRegistry::new(&runtime).unwrap();
    register_constructors(&mut registry, &plugin);
    let context = queue.query::<IUnknown>().unwrap();
    for name in [b"ncb".as_slice(), b"json".as_slice()] {
        let format = Format::new(formats.format(NcCopyFromBufferOffset::new(0, name)).into_result().unwrap(), Limits::default());
        let limits = GraphLimits::default();
        let saved = save_arc(&format, &registry, &object, limits).unwrap();
        let restored = restore_arc_with_context::<ExampleObjectAbi>(&format, &registry, &saved, Some(&context), limits).unwrap();
        assert_eq!(restored.extent(), extent);
        assert_eq!(save_arc(&format, &registry, &restored, limits).unwrap(), saved);
        restored.resize(Extent { width: 45, height: 32 }).into_result().unwrap();
        let message = messages.try_recv().unwrap();
        assert!(message.source.same_object(&restored.downgrade()));
        assert_eq!((message.extent.width, message.extent.height), (45, 32));
        drop(restored);
        assert!(message.source.upgrade().unwrap().is_none(), "queued weak origin must expire");
    }
    drop(object);
    assert!(weak.upgrade().unwrap().is_none(), "final release must destroy the plugin value");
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
        Err(neocogi_com_sdk::NC_E_INVALID_ARG)
    );
    assert_eq!(runtime.plugins().unwrap(), state, "a conflict must preserve the shared catalog");
    drop(root);
    qualify_concurrent_registration(runtime, &peer, marker);
}

/// Exercise B's nested registration and acquisition while the host publishes
/// unrelated plugins. Check identities after the writer has finished.
#[cfg(not(feature = "monolith"))]
fn qualify_concurrent_registration(runtime: &RuntimeHandle, peer: &RegisteredPlugin, marker: neocogi_com_sdk::NcGuid) {
    use neocogi_com_sdk::{NcPluginDescriptor, NcStaticUtf8};

    /// Give each registration a distinct identity and a process-lived factory.
    const fn descriptor(name: &'static str) -> NcPluginDescriptor {
        NcPluginDescriptor {
            plugin_id: guid_from_qualified_name(name),
            qualified_name: NcStaticUtf8::from_static(name),
            ..*neocogi_com_serialization::plugin_descriptor()
        }
    }
    static UNRELATED: [NcPluginDescriptor; 4] = [
        descriptor("nc.tests.concurrent.one"),
        descriptor("nc.tests.concurrent.two"),
        descriptor("nc.tests.concurrent.three"),
        descriptor("nc.tests.concurrent.four"),
    ];

    let bound = peer.bind_root::<ExampleFactoryAbi>().unwrap();
    let start = std::sync::Barrier::new(2);
    std::thread::scope(|scope| {
        scope.spawn(|| {
            start.wait();
            for plugin in &UNRELATED {
                // SAFETY: the static descriptors and their factory code are linked into this host.
                unsafe { runtime.register_plugin_descriptor(plugin) }.unwrap();
            }
        });
        start.wait();
        for _ in 0..32 {
            drop(bound.acquire().unwrap());
        }
    });

    // The binding must still work after growth regardless of thread scheduling.
    drop(bound.acquire().unwrap());
    let plugins = runtime.plugins().unwrap();
    assert_eq!(plugins.iter().filter(|plugin| plugin.plugin_id == marker).count(), 1);
    for other in &UNRELATED {
        assert!(plugins.iter().any(|plugin| plugin.plugin_id == other.plugin_id));
    }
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

/// Adds private constructor entries from the application-selected provider.
#[cfg(feature = "monolith")]
fn register_constructors(registry: &mut ObjectFactoryRegistry, _plugin: &RegisteredPlugin) {
    // SAFETY: the linked provider owns process-lived type information and readers.
    unsafe { registry.import_static(nc_example_com::persistence_constructors()) }.unwrap();
}

/// Adds private constructor entries from the already loaded native module.
#[cfg(not(feature = "monolith"))]
fn register_constructors(registry: &mut ObjectFactoryRegistry, plugin: &RegisteredPlugin) {
    registry.register_plugin(plugin).unwrap();
}
