//! Atomic publication of self-contained plugin descriptors.
//!
//! Metadata validation happens before the catalog lock is acquired.
//! The exclusive phase checks dependencies and plugin identity, then publishes
//! the plugin record and its lookup index together. Contract compatibility belongs to typed factory
//! acquisition and interface transfers, so registration never traverses IDL.

use neocogi_com::{NC_COM_RUNTIME_MAX_REGISTERED_PLUGINS, NC_E_INVALID_ARG, NC_E_OUT_OF_RANGE, NcPluginDescriptor, NcPluginInfo, NcStatus};
use crate::descriptor::ValidatedPluginDescriptor;
use crate::inspection::plugin_info;

use crate::plugin_registry::{PluginRegistry, PluginOrigin, RegisteredPlugin};
use crate::state::RuntimeState;

/// Validates one descriptor with its actual origin before atomic publication.
///
/// # Safety
///
/// The pointer meets [`neocogi_com::validate_plugin_descriptor`]'s readable header
/// requirements.
/// For the current ABI, the aligned descriptor, strings, signature bytes,
/// dependency table, and code remain live and immutable for the process.
pub(crate) unsafe fn prepare_factory_plugin(plugin: *const NcPluginDescriptor, origin: PluginOrigin) -> Result<RegisteredPlugin, NcStatus> {
    // SAFETY: The caller provides the descriptor and every referenced lifetime.
    let descriptor = unsafe { ValidatedPluginDescriptor::new(plugin) }?;
    Ok(RegisteredPlugin { descriptor, origin })
}

impl RuntimeState {
    /// Registers one plugin after validating metadata outside the catalog lock.
    ///
    /// # Safety
    ///
    /// The pointer must satisfy [`prepare_factory_plugin`]'s prefix and
    /// process-wide lifetime requirements.
    pub(crate) unsafe fn register_plugin_descriptor(&self, plugin: *const NcPluginDescriptor) -> Result<NcPluginInfo, NcStatus> {
        // SAFETY: The caller supplies the immutable metadata and code lifetime.
        let plugin = unsafe { prepare_factory_plugin(plugin, PluginOrigin::Static) }?;
        self.write_catalog().commit_factory_plugin_registration(plugin)
    }
}

impl PluginRegistry {
    /// Validates dependencies and publishes one complete registered view under the same guard.
    pub(crate) fn commit_factory_plugin_registration(&mut self, plugin: RegisteredPlugin) -> Result<NcPluginInfo, NcStatus> {
        self.validate_plugin_dependencies(plugin.descriptor.dependencies())?;
        if let Some(existing) = self.find(plugin.descriptor.id()) {
            return if existing.1.descriptor.as_ptr() == plugin.descriptor.as_ptr() {
                Ok(plugin_info(existing))
            } else {
                Err(NC_E_INVALID_ARG)
            };
        }
        // Repeats return above. Each new descriptor uses one slot regardless of origin.
        if self.len() >= NC_COM_RUNTIME_MAX_REGISTERED_PLUGINS {
            return Err(NC_E_OUT_OF_RANGE);
        }
        // Validation derives the ID from the normative name. The existing
        // plugin index therefore detects reused names and IDs together; a
        // second pair of name/ID maps would only duplicate that authority.
        Ok(plugin_info(self.insert(plugin)))
    }
}

#[cfg(test)]
pub(crate) use tests::capacity_plugins;

#[cfg(test)]
mod tests {
    use core::ptr;
    use neocogi_com::{
        NC_COM_ABI_MAGIC, NC_COM_ABI_VERSION, NC_E_ABI_VERSION, NC_E_NOT_FOUND, NcAbiDigest, NcFactoryResult, NcInterfaceId, NcPluginDependencyDescriptor,
        NcStaticUtf8, guid_from_qualified_name,
    };
    use super::*;

    /// Metadata-only fixture: registration must never call the bootstrap.
    unsafe extern "C" fn acquire_stub(_host: *const neocogi_com::NcHostApi) -> NcFactoryResult {
        panic!("registration must not invoke plugin code")
    }

    /// Self-contained plugin description with no contract-module dependencies.
    static PLUGIN: NcPluginDescriptor = NcPluginDescriptor {
        abi_magic: NC_COM_ABI_MAGIC,
        abi_version: NC_COM_ABI_VERSION,
        plugin_id: guid_from_qualified_name("nc.tests.factory_plugin"),
        qualified_name: NcStaticUtf8::from_static("nc.tests.factory_plugin"),
        plugin_version: NcStaticUtf8::from_static("1.0.0"),
        dependency_count: 0,
        dependencies: ptr::null(),
        root_factory: NcInterfaceId::new(guid_from_qualified_name("nc.tests.Factory"), NcAbiDigest::from_static(&[5; 32])),
        acquire: Some(acquire_stub),
    };

    /// Fixed process-lived names model independent loaded plugins without
    /// leaking per-test allocations. Four decimal digits cover the capacity.
    static CAPACITY_NAMES: [[u8; 30]; NC_COM_RUNTIME_MAX_REGISTERED_PLUGINS] = {
        assert!(NC_COM_RUNTIME_MAX_REGISTERED_PLUGINS <= 10_000);
        let mut names = [*b"nc.tests.capacity.moduleid0000"; NC_COM_RUNTIME_MAX_REGISTERED_PLUGINS];
        let mut index = 0;
        while index < names.len() {
            let mut number = index;
            let mut digit = 0;
            while digit < 4 {
                names[index][29 - digit] = b'0' + (number % 10) as u8;
                number /= 10;
                digit += 1;
            }
            index += 1;
        }
        names
    };

    /// Complete immutable descriptors obey the production process-lifetime
    /// contract and leave no intentionally unreachable heap storage for Miri.
    struct CapacityPlugins {
        /// Every pointer refers to CAPACITY_NAMES or the immutable PLUGIN fields.
        descriptors: [NcPluginDescriptor; NC_COM_RUNTIME_MAX_REGISTERED_PLUGINS],
    }
    // SAFETY: this private fixture contains only immutable process-lived views,
    // with no thread-affine owner or destructor. Initialization publishes once.
    unsafe impl Send for CapacityPlugins {}

    /// Hash names once at runtime rather than exceeding the const-evaluation
    /// budget. The OnceLock itself owns the complete inline descriptor storage.
    pub(crate) fn capacity_plugins() -> &'static [NcPluginDescriptor] {
        static PLUGINS: std::sync::OnceLock<CapacityPlugins> = std::sync::OnceLock::new();
        &PLUGINS
            .get_or_init(|| {
                let mut descriptors = [PLUGIN; NC_COM_RUNTIME_MAX_REGISTERED_PLUGINS];
                for (descriptor, name) in descriptors.iter_mut().zip(&CAPACITY_NAMES) {
                    // SAFETY: the template and generated decimal digits are all ASCII.
                    let name = unsafe { core::str::from_utf8_unchecked(name) };
                    descriptor.plugin_id = guid_from_qualified_name(name);
                    descriptor.qualified_name = NcStaticUtf8::from_static(name);
                }
                CapacityPlugins { descriptors }
            })
            .descriptors
    }

    /// Publication and repeated registration share the same immutable identity.
    #[test]
    fn registration_is_atomic_and_idempotent_without_constructing_a_factory() {
        let runtime = RuntimeState::new();
        // SAFETY: The fixture and its referenced signature are immutable statics.
        let first = unsafe { runtime.register_plugin_descriptor(&PLUGIN) }.unwrap();
        assert_eq!(first.registration.index(), 0);
        assert_eq!(unsafe { runtime.register_plugin_descriptor(&PLUGIN) }, Ok(first));
        // The first static origin also survives a later dynamic encounter of
        // the same descriptor without using another slot.
        let repeat = unsafe {
            prepare_factory_plugin(
                &PLUGIN,
                PluginOrigin::Dynamic {
                    path: "later-dynamic-path".into(),
                    constructors: Ok(None),
                },
            )
        }
        .unwrap();
        assert_eq!(runtime.write_catalog().commit_factory_plugin_registration(repeat), Ok(first));
        let catalog = runtime.read_catalog();
        assert!(catalog.contains_plugin(PLUGIN.plugin_id));
        assert_eq!(catalog.len(), 1);
        assert!(matches!(catalog.find(PLUGIN.plugin_id).unwrap().1.origin, PluginOrigin::Static));
        assert_eq!(catalog.find(PLUGIN.plugin_id).map(plugin_info), Some(first));
        assert_eq!(catalog.plugins().map(plugin_info).next(), Some(first));
    }

    /// A retired descriptor prefix must be rejected before catalog publication.
    #[test]
    fn static_registration_rejects_the_retired_descriptor_prefix() {
        let runtime = RuntimeState::new();
        let previous_abi = [0x4e43_4142_u32, NC_COM_ABI_VERSION];
        // SAFETY: The old descriptor grants aligned, initialized version storage.
        // Unsupported versions need no descriptor body or process-lived backing.
        assert_eq!(
            unsafe { runtime.register_plugin_descriptor(previous_abi.as_ptr().cast()) },
            Err(NC_E_ABI_VERSION)
        );
        assert_eq!(runtime.read_catalog().len(), 0);
    }

    /// A missing plugin must leave both plugin and name indexes unchanged.
    #[test]
    fn missing_dependency_does_not_publish_partial_registration() {
        static DEPENDENCIES: [NcPluginDependencyDescriptor; 1] = [NcPluginDependencyDescriptor {
            plugin_id: guid_from_qualified_name("nc.tests.missing"),
        }];
        static DEPENDENT: NcPluginDescriptor = NcPluginDescriptor {
            dependency_count: 1,
            dependencies: DEPENDENCIES.as_ptr(),
            ..PLUGIN
        };
        let runtime = RuntimeState::new();
        // SAFETY: the descriptor and its dependency table are process-lived.
        assert_eq!(unsafe { runtime.register_plugin_descriptor(&DEPENDENT) }, Err(NC_E_NOT_FOUND));
        let catalog = runtime.read_catalog();
        assert!(!catalog.contains_plugin(PLUGIN.plugin_id));
        assert_eq!(catalog.len(), 0);
    }

    /// Validates a real descriptor with process-lifetime test metadata, then adds
    /// actual dynamic provenance to isolate catalog accounting from native I/O.
    fn dynamic_fixture(description: &'static NcPluginDescriptor) -> RegisteredPlugin {
        // SAFETY: each fixture descriptor references immutable static UTF-8.
        let name = unsafe { description.qualified_name.as_str() }.unwrap();
        // SAFETY: The complete graph is immutable static metadata and code.
        unsafe {
            prepare_factory_plugin(
                description,
                PluginOrigin::Dynamic {
                    path: name.into(),
                    constructors: Ok(None),
                },
            )
        }
        .unwrap()
    }

    /// Static and dynamic registrations share the catalog limit. Repeats
    /// preserve their first origin and conflicts leave the catalog untouched.
    #[test]
    fn catalog_capacity_counts_both_origins_and_preserves_first_registration() {
        let runtime = RuntimeState::new();
        let descriptions = capacity_plugins();
        let first = runtime
            .write_catalog()
            .commit_factory_plugin_registration(dynamic_fixture(&descriptions[0]))
            .unwrap();
        // SAFETY: all fixture descriptors and their backing remain process-lived.
        let first_static = unsafe { runtime.register_plugin_descriptor(&descriptions[1]) }.unwrap();
        assert_eq!(first_static.registration.index(), 1);
        for (index, description) in descriptions.iter().enumerate().skip(2) {
            let info = runtime
                .write_catalog()
                .commit_factory_plugin_registration(dynamic_fixture(description))
                .unwrap();
            assert_eq!(info.registration.index(), index);
        }
        let id = descriptions[0].plugin_id;
        // SAFETY: The fixture uses immutable static metadata.
        let repeat = unsafe {
            prepare_factory_plugin(
                &descriptions[0],
                PluginOrigin::Dynamic {
                    path: "alternate-path".into(),
                    constructors: Ok(None),
                },
            )
        }
        .unwrap();
        assert_eq!(runtime.write_catalog().commit_factory_plugin_registration(repeat), Ok(first));
        // SAFETY: all fixture descriptors and their backing remain process-lived.
        assert_eq!(unsafe { runtime.register_plugin_descriptor(&descriptions[1]) }, Ok(first_static));
        let repeat = dynamic_fixture(&descriptions[1]);
        assert_eq!(runtime.write_catalog().commit_factory_plugin_registration(repeat), Ok(first_static));

        static OVERFLOW: NcPluginDescriptor = NcPluginDescriptor {
            plugin_id: guid_from_qualified_name("nc.tests.capacity.overflow"),
            qualified_name: NcStaticUtf8::from_static("nc.tests.capacity.overflow"),
            ..PLUGIN
        };
        static CONFLICT: NcPluginDescriptor = NcPluginDescriptor {
            plugin_id: guid_from_qualified_name("nc.tests.capacity.moduleid0000"),
            qualified_name: NcStaticUtf8::from_static("nc.tests.capacity.moduleid0000"),
            ..PLUGIN
        };
        let overflow = dynamic_fixture(&OVERFLOW);
        let overflow_id = overflow.descriptor.id();
        assert_eq!(runtime.write_catalog().commit_factory_plugin_registration(overflow), Err(NC_E_OUT_OF_RANGE));
        // SAFETY: the overflow descriptor and its backing remain process-lived.
        assert_eq!(unsafe { runtime.register_plugin_descriptor(&OVERFLOW) }, Err(NC_E_OUT_OF_RANGE));
        let conflict = dynamic_fixture(&CONFLICT);
        assert_eq!(runtime.write_catalog().commit_factory_plugin_registration(conflict), Err(NC_E_INVALID_ARG));

        let catalog = runtime.read_catalog();
        assert_eq!(catalog.len(), NC_COM_RUNTIME_MAX_REGISTERED_PLUGINS);
        assert!(!catalog.contains_plugin(overflow_id));
        // The original raw view must survive catalog growth and a repeated load.
        let current = crate::inspection::plugin_info(catalog.find(id).unwrap());
        assert_eq!(current.library_path, first.library_path);
        assert!(!first.library_path.data.is_null());
        // SAFETY: This append-only runtime owns the immutable path until it drops.
        let original = unsafe { std::slice::from_raw_parts(first.library_path.data, first.library_path.len) };
        assert_eq!(original, b"nc.tests.capacity.moduleid0000");
    }
}
