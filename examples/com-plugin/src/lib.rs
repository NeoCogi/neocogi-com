//! One plugin implementation built as either a shared library or a linked Rust library.

use neocogi_com_serialization::ncb as binary;
use std::{
    cell::{Cell, OnceCell, RefCell},
    ptr::NonNull,
    rc::Rc,
};
extern crate self as neocogi_example_com_plugin;
/// Independently generated bindings from the common example IDL.
pub mod contracts;
use neocogi_com_sdk::{
    ComArc, ComBox, ComMut, ComObject, ComRaw, ComRef, ComStringExt, ComWeak, INcStringAbi, IUnknown, NcString, NcValueRef, NcBytes, INcBytesAbi, NcGuid,
    NcRawSharedOwner, NcStatus, NC_E_BUSY, NC_E_INVALID_ARG, NC_E_OUT_OF_RANGE, NC_E_POINTER, NC_GUID_NIL, NC_OK, com_object,
};
use neocogi_com_sdk::persistence::{
    IObjectReaderAbi, IObjectWriterAbi, IPersistable, NcArcReadEntry, NcPersistenceConstructors, ObjectReader, ObjectWriter, ReadObject,
};
#[path = "../../com-host/support/extent_state.rs"]
mod extent_state;
use extent_state::{ExtentState, PERSISTENT_KIND};

use crate::contracts::{
    ExampleFactory, ExampleObject, ExampleObjectAbi, Extent, ExtentBinding, ExtentNotification, ExtentReport, ICompositionFactory, IEditableWidget,
    IEditableWidgetAbi, IExtentObserverAbi, IMeasured,
    IMountedComposition, IMountedCompositionAbi,
};

/// Private mutable object constructed only through `ExampleFactory`.
#[com_object(interfaces(crate::contracts::ExampleObject, neocogi_com_sdk::persistence::IPersistable), persist = "nc.examples.DynamicExampleObject")]
struct DynamicExampleObject {
    /// Dimensions owned entirely by this COM object allocation.
    extent: Cell<Extent>,
    /// Optional concrete destination, excluded from the persistent state.
    #[com_persist(skip)]
    observer: Option<ComArc<IExtentObserverAbi>>,
    /// Weak identity of this allocation, filled before any caller receives an owner.
    #[com_persist(skip)]
    source: OnceCell<ComWeak<ExampleObjectAbi>>,
    /// Caption owned by the implementation, excluded from persistent dimensions.
    #[com_persist(skip)]
    caption: RefCell<Option<ComArc<INcStringAbi>>>,
}

impl DynamicExampleObject {
    /// Initializes the same private Rust value for ordinary construction and restore.
    fn new(extent: Extent, observer: Option<ComArc<IExtentObserverAbi>>) -> Self {
        Self { extent: Cell::new(extent), observer, source: OnceCell::new(), caption: RefCell::new(None) }
    }

    /// Completes the weak notification source before transferring an owner.
    fn allocate(self) -> Result<ComArc<ExampleObjectAbi>, NcStatus> {
        let observed = self.observer.is_some();
        let owner = ComArc::<ExampleObjectAbi>::try_new(self)?;
        if observed {
            let allocation = NonNull::new(owner.as_raw().object).ok_or(NC_E_POINTER)?;
            // SAFETY: this exact owner was just constructed from DynamicExampleObject.
            let value = unsafe { Self::borrow_abi_ref(allocation) }?;
            value.source.set(owner.try_downgrade()?).map_err(|_| NC_E_INVALID_ARG)?;
        }
        Ok(owner)
    }
}

impl ReadObject for DynamicExampleObject {
    fn read(reader: &mut ObjectReader<'_>) -> Result<Self, NcStatus> {
        let (extent,) = Self::read_fields(reader)?;
        Ok(Self::new(extent.get(), reader.construction_context()?))
    }
}

impl IMeasured for DynamicExampleObject {
    /// Returns the current dimensions by ABI-safe value copy.
    fn extent(&self) -> Result<Extent, NcStatus> {
        Ok(self.extent.get())
    }
    /// Writes only fresh copied records into caller storage, without implementation scratch.
    fn reports(&self, mut output: neocogi_com_sdk::NcOutputWriter<'_, ExtentReport>) -> Result<u32, NcStatus> {
        if output.capacity() >= 2 {
            output.extend_from_slice(&[ExtentReport::Current { extent: self.extent.get(), usable: true }, ExtentReport::Empty])?;
        }
        Ok(2)
    }
}

impl ExampleObject for DynamicExampleObject {
    /// Keeps the caption field borrowed while the caller uses its borrow source.
    fn caption<R>(&self, callback: impl for<'borrow> FnOnce(Result<Option<ComRef<'borrow, INcStringAbi>>, NcStatus>) -> R) -> R {
        match self.caption.try_borrow() {
            Ok(field) => callback(Ok(field.as_ref().map(ComArc::as_com_ref))),
            Err(_) => callback(Err(NC_E_BUSY)),
        }
    }

    /// Copies a caption through the read-only interface into private storage.
    fn set_caption(&self, caption: Option<ComRef<'_, INcStringAbi>>) -> Result<(), NcStatus> {
        let caption = caption.map(|text| text.to_string()).transpose()?.map(|text| NcString::from_utf8_str(&text));
        let old = std::mem::replace(&mut *self.caption.try_borrow_mut().map_err(|_| NC_E_BUSY)?, caption);
        drop(old);
        Ok(())
    }

    fn layout_info(
        &self,
        mut has_area: neocogi_com_sdk::NcOutputWriter<'_, bool>,
        mut orientation: neocogi_com_sdk::NcOutputWriter<'_, bool>,
    ) -> Result<Option<ComArc<INcStringAbi>>, NcStatus> {
        let extent = self.extent.get();
        has_area.push(extent.width != 0 && extent.height != 0)?;
        orientation.extend_from_slice(&[extent.height > extent.width, extent.width > extent.height])?;
        Ok(self.caption.try_borrow().map_err(|_| NC_E_BUSY)?.clone())
    }

    /// Commits dimensions before invoking the observer.
    fn resize(&self, extent: Extent) -> Result<(), NcStatus> {
        self.extent.set(extent);
        if let Some(observer) = &self.observer {
            let source = self.source.get().expect("constructor initialized the notification source").try_clone()?;
            observer.changed(NcValueRef::new(&ExtentNotification { source, extent })?)?;
        }
        Ok(())
    }
}

/// Shared local root of the two typed construction interfaces.
#[com_object(interfaces(crate::contracts::ExampleFactory, crate::contracts::ICompositionFactory))]
struct DynamicExampleFactory {
    /// The factory and each widget retain this count independently.
    destroyed_widgets: Rc<Cell<u32>>,
}

impl ExampleFactory for DynamicExampleFactory {
    /// Constructs one typed object without consulting a runtime class table.
    fn create(&self, extent: Extent, events: NcValueRef<'_, crate::contracts::ExtentBinding>) -> Result<ComArc<ExampleObjectAbi>, NcStatus> {
        let observer = match events.to_owned()? {
            ExtentBinding::Unobserved => None,
            ExtentBinding::Observed(observer) => Some(observer),
        };
        DynamicExampleObject::new(extent, observer).allocate()
    }
}

impl ICompositionFactory for DynamicExampleFactory {
    /// Creates the child, moves it into the mount and transfers the mount.
    fn composition(&self) -> Result<ComBox<IMountedCompositionAbi>, NcStatus> {
        let child = ComBox::new(EditableWidget {
            extent: Extent { width: 8, height: 6 },
            destroyed_widgets: Rc::clone(&self.destroyed_widgets),
        });
        Ok(ComBox::new(MountedComposition { child }))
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

impl IPersistable for DynamicExampleObject {
    fn write(&self, writer: ComMut<'_, IObjectWriterAbi>) -> Result<(), NcStatus> {
        self.write_fields(&mut ObjectWriter::new(writer))
    }

    /// Returns a recipe identity independent from ABI revisions.
    fn type_id(&self) -> Result<NcGuid, NcStatus> {
        Ok(PERSISTENT_KIND)
    }
    /// The persistent record has one explicitly supported revision.
    fn schema_version(&self) -> Result<u32, NcStatus> {
        Ok(1)
    }
    /// Snapshot captures current dimensions through the shared typed codec.
    fn save_state(&self) -> Result<ComArc<INcBytesAbi>, NcStatus> {
        let extent = self.extent.get();
        let state = ExtentState {
            width: extent.width,
            height: extent.height,
        };
        Ok(NcBytes::from_vec(binary::to_vec(&state).map_err(|_| NC_E_INVALID_ARG)?))
    }
    /// This ordinary object is a leaf in the persistent tree.
    fn child_count(&self) -> Result<u32, NcStatus> {
        Ok(0)
    }
    /// A leaf has no valid child indices.
    fn child(&self, _: u32) -> Result<ComArc<IUnknown>, NcStatus> {
        Err(NC_E_OUT_OF_RANGE)
    }
}

/// Constructs an extent object and completes its private weak source before publication.
///
/// # Safety
/// The caller lends an exact exclusive reader and supplies writable result storage.
unsafe extern "C" fn read_extent(source: ComRaw<IObjectReaderAbi>, out: *mut NcRawSharedOwner<IUnknown>) -> NcStatus {
    if out.is_null() || !out.is_aligned() {
        return NC_E_POINTER;
    }
    let read = || {
        // SAFETY: the caller lends a live exact scoped reader for this call.
        let source = unsafe { ComMut::try_from_raw(source) }?;
        DynamicExampleObject::read(&mut ObjectReader::new(source))?.allocate()?.into_interface::<IUnknown>()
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
        read: Some(read_extent),
    }];
    static TABLE: NcPersistenceConstructors = NcPersistenceConstructors {
        size: core::mem::size_of::<NcPersistenceConstructors>(),
        plugin_id: neocogi_com_sdk::guid_from_qualified_name("nc.examples.factory_plugin_component"),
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
