//! One plugin implementation built as either a shared library or a linked Rust library.

use std::{
    cell::{Cell, OnceCell, RefCell},
    rc::Rc,
};
extern crate self as neocogi_example_com_plugin;
/// Independently generated bindings from the common example IDL.
pub mod contracts;
use neocogi_com_sdk::ComResult;
use neocogi_com_sdk::{
    ComArc, ComBox, ComMut, ComObject, ComRaw, ComRef, ComStringExt, ComWeak, INcStringAbi, IUnknown, NcString, NcValueRef, NcRawSharedOwner, NcStatus,
    SharedBorrow, NC_E_BUSY, NC_E_INVALID_ARG, NC_E_POINTER, NC_GUID_NIL, NC_OK, com_object,
};
use neocogi_com_sdk::persistence::{IObjectReaderAbi, NcArcReadEntry, NcPersistenceConstructors, ObjectReader};
use crate::contracts::{
    ExampleFactory, ExampleObject, ExampleObjectAbi, Extent, ExtentBinding, ExtentNotification, ExtentReport, ICompositionFactory, IEditableWidget,
    IEditableWidgetAbi, IExtentObserverAbi, IMeasured, IMountedComposition, IMountedCompositionAbi,
};

/// Private mutable object constructed only through `ExampleFactory`.
#[com_object(crate::contracts::ExampleObject, persist = "nc.examples.DynamicExampleObject")]
struct DynamicExampleObject {
    /// Dimensions owned entirely by this COM object allocation.
    extent: Cell<Extent>,
    /// Optional concrete destination, excluded from the persistent state.
    #[com_persist(skip)]
    observer: Option<ComArc<IExtentObserverAbi>>,
    /// Weak identity of this allocation, filled before any caller receives an owner.
    #[com_persist(skip)]
    source: OnceCell<ComWeak<ExampleObjectAbi>>,
    /// Shared setters replace the caption independently of persisted dimensions.
    /// Borrow the field only for replacement or retaining a snapshot.
    #[com_persist(skip)]
    caption: RefCell<Option<ComArc<INcStringAbi>>>,
}

impl DynamicExampleObject {
    /// Initializes an ordinary object with the same transient defaults as the generated reader.
    fn new(extent: Extent, observer: Option<ComArc<IExtentObserverAbi>>) -> Self {
        Self {
            extent: Cell::new(extent),
            observer,
            source: OnceCell::new(),
            caption: RefCell::new(None),
        }
    }

    /// Completes the weak notification source before transferring an owner.
    fn allocate(self) -> Result<ComArc<ExampleObjectAbi>, NcStatus> {
        let observed = self.observer.is_some();
        let owner = ComArc::<ExampleObjectAbi>::try_new(self)?;
        if observed {
            let allocation = SharedBorrow::from_arc(&owner).allocation_key();
            // SAFETY: this exact owner was just constructed from DynamicExampleObject.
            let value = unsafe { Self::borrow_abi_ref(allocation) }?;
            value.source.set(owner.try_downgrade()?).map_err(|_| NC_E_INVALID_ARG)?;
        }
        Ok(owner)
    }
}

impl IMeasured for DynamicExampleObject {
    /// Returns the current dimensions by ABI-safe value copy.
    fn extent(&self) -> Extent {
        self.extent.get()
    }
    /// Writes only fresh copied records into caller storage, without implementation scratch.
    fn reports(&self, mut output: neocogi_com_sdk::NcOutputWriter<'_, ExtentReport>) -> ComResult<u32, NcStatus> {
        ComResult::from_fn(|| {
            if output.capacity() >= 2 {
                output.extend_from_slice(&[ExtentReport::Current { extent: self.extent.get(), usable: true }, ExtentReport::Empty])?;
            }
            Ok(2)
        })
    }
}

impl ExampleObject for DynamicExampleObject {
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
            let caption = Option::<ComRef<'_, INcStringAbi>>::from(caption)
                .map(|text| text.to_string())
                .transpose()?
                .map(NcString::from_string);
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

    /// Commits dimensions before invoking the observer.
    fn resize(&self, extent: Extent) -> ComResult<(), NcStatus> {
        ComResult::from_fn(|| {
            self.extent.set(extent);
            if let Some(observer) = &self.observer {
                let source = self.source.get().expect("constructor initialized the notification source").try_clone()?;
                observer.changed(NcValueRef::new(&ExtentNotification { source, extent })?).into_result()?;
            }
            Ok(())
        })
    }
}

/// Shared local root of the two typed construction interfaces.
#[com_object(interfaces(crate::contracts::ExampleFactory, crate::contracts::ICompositionFactory))]
struct DynamicExampleFactory {
    /// The factory and each widget retain this count independently.
    #[com_persist(skip)]
    destroyed_widgets: Rc<Cell<u32>>,
}

impl ExampleFactory for DynamicExampleFactory {
    /// Constructs one typed object without consulting a runtime class table.
    fn create(&self, extent: Extent, events: NcValueRef<'_, crate::contracts::ExtentBinding>) -> ComResult<ComArc<ExampleObjectAbi>, NcStatus> {
        ComResult::from_fn(|| {
            let observer = match events.to_owned()? {
                ExtentBinding::Unobserved => None,
                ExtentBinding::Observed(observer) => Some(observer),
            };
            DynamicExampleObject::new(extent, observer).allocate()
        })
    }
}

impl ICompositionFactory for DynamicExampleFactory {
    /// Creates the child, moves it into the mount and transfers the mount.
    fn composition(&self) -> ComBox<IMountedCompositionAbi> {
        let child = ComBox::new(EditableWidget {
            extent: Extent { width: 8, height: 6 },
            destroyed_widgets: Rc::clone(&self.destroyed_widgets),
        });
        ComBox::new(MountedComposition { child })
    }

    fn destroyed_widgets(&self) -> u32 {
        self.destroyed_widgets.get()
    }
}

/// A uniquely owned mount stores one uniquely owned interface.
#[com_object(crate::contracts::IMountedComposition, ownership = exclusive)]
struct MountedComposition {
    /// Provides the child for the lifetime of either receiver borrow.
    child: ComBox<IEditableWidgetAbi>,
}

impl IMountedComposition for MountedComposition {
    fn widget(&self) -> ComRef<'_, IEditableWidgetAbi> {
        self.child.as_com_ref()
    }

    fn widget_mut(&mut self) -> ComMut<'_, IEditableWidgetAbi> {
        self.child.as_com_mut()
    }
}

/// Exclusive borrowing permits plain mutable dimensions.
#[com_object(crate::contracts::IEditableWidget, ownership = exclusive)]
struct EditableWidget {
    /// Dimensions managed by the widget's sole owner.
    extent: Extent,
    /// Shared with the factory so the host can observe implementation-side drop.
    #[com_persist(skip)]
    destroyed_widgets: Rc<Cell<u32>>,
}

impl IEditableWidget for EditableWidget {
    fn extent(&self) -> Extent {
        self.extent
    }

    fn set_extent(&mut self, extent: Extent) {
        self.extent = extent;
    }
}

impl Drop for EditableWidget {
    fn drop(&mut self) {
        self.destroyed_widgets.set(self.destroyed_widgets.get().wrapping_add(1));
    }
}

/// Acquires one owned root; object construction remains on its typed methods.
#[neocogi_com_sdk::plugin(name = "nc.examples.factory_plugin_component")]
fn acquire_root(_runtime: ::neocogi_com_sdk::RuntimeHandle) -> Result<neocogi_com_sdk::ComArc<crate::contracts::ExampleFactoryAbi>, neocogi_com_sdk::NcStatus> {
    Ok(ComArc::new(DynamicExampleFactory { destroyed_widgets: Rc::new(Cell::new(0)) }))
}

/// Constructs an extent object and completes its private weak source before publication.
///
/// # Safety
/// The caller passes an exact, mutably borrowed reader and supplies writable result storage.
unsafe extern "C" fn read_extent(source: ComRaw<IObjectReaderAbi>, out: *mut NcRawSharedOwner<IUnknown>) -> NcStatus {
    if out.is_null() || !out.is_aligned() {
        return NC_E_POINTER;
    }
    let read = || {
        // SAFETY: the caller passes a live, mutably borrowed scoped reader for this call.
        let source = unsafe { ComMut::try_from_raw(source) }?;
        let mut reader = ObjectReader::new(source);
        let mut value = reader.read_value::<DynamicExampleObject>()?;
        // The caller supplies a fresh observer. Only the extent comes from the file.
        value.observer = reader.construction_context()?;
        value.allocate()?.into_interface::<IUnknown>()
    };
    match read() {
        Ok(owner) => {
            // SAFETY: only successful construction transfers a credit into the caller's output.
            unsafe { out.write(owner.into_raw()) };
            NC_OK
        }
        Err(status) => status.normalize_error(),
    }
}

/// Returns the immutable provider table for explicit registration in a monolith.
pub fn persistence_constructors() -> &'static NcPersistenceConstructors {
    static ARCS: [NcArcReadEntry; 1] = [NcArcReadEntry {
        type_info: neocogi_com_sdk::__ComSharedInner::<DynamicExampleObject>::type_info(),
        saved_alias: NC_GUID_NIL,
        input_schema: core::ptr::null(),
        input_schema_len: 0,
        read: Some(read_extent),
    }];
    static TABLE: NcPersistenceConstructors = NcPersistenceConstructors {
        size: core::mem::size_of::<NcPersistenceConstructors>(),
        plugin_id: plugin_descriptor().plugin_id,
        arcs: ARCS.as_ptr(),
        arc_count: ARCS.len(),
        boxes: core::ptr::null(),
        box_count: 0,
    };
    &TABLE
}

/// Publishes private class constructors from the same pinned image as the descriptor.
///
/// # Safety
/// A non-null output is aligned and writable for one table pointer.
#[cfg(feature = "dynamic-plugin")]
#[unsafe(no_mangle)]
pub unsafe extern "C" fn nc_get_persistence_constructors(out: *mut *const NcPersistenceConstructors) -> NcStatus {
    if out.is_null() || !out.is_aligned() {
        return NC_E_POINTER;
    }
    // SAFETY: the native caller supplies the writable slot and the table is static.
    unsafe { out.write(persistence_constructors()) };
    NC_OK
}
