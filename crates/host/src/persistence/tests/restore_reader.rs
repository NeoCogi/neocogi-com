//! Independent NCB fixture with a configurable depth and observable scopes.

use super::*;
use neocogi_com_sdk::{ComRaw, NcRawSharedOwner, NcOutputWriter, NC_E_BUSY, NC_E_INVALID_ARG, NC_E_OUT_OF_MEMORY, NC_E_OUT_OF_RANGE, NC_OK};
use std::cell::RefCell;

type BinaryLimits = neocogi_com_sdk::serialization::Limits;

/// Records in the deep chain, which also determine the worker's stack budget.
pub(super) const DEPTH: u32 = 8192;

thread_local! {
    pub(super) static ENABLED: Cell<bool> = const { Cell::new(false) };
    static SOURCE_DROPS: Cell<usize> = const { Cell::new(0) };
    static FINISHES: Cell<usize> = const { Cell::new(0) };
    static REPORTS: Cell<usize> = const { Cell::new(0) };
    static EVENTS: RefCell<Vec<(char, u32)>> = const { RefCell::new(Vec::new()) };
}

#[neocogi_com_sdk::com_object(IDeserializer, ownership = exclusive)]
pub(super) struct Reader {
    bytes: Vec<u8>,
    offset: usize,
    limits: BinaryLimits,
    scopes: Vec<Scope>,
    started: bool,
}

enum Scope {
    Open,
    Sequence(u32),
    Complete,
}

impl Reader {
    pub(super) fn create(bytes: &[u8], limits: BinaryLimits) -> Result<ComBox<IDeserializerAbi>, NcStatus> {
        if bytes.len() > limits.bytes || !bytes.starts_with(b"NCB\x01") {
            return Err(NC_E_INVALID_ARG);
        }
        Ok(ComBox::new(Self {
            bytes: bytes.to_vec(),
            offset: 4,
            limits,
            scopes: Vec::new(),
            started: false,
        }))
    }

    fn scalar<const N: usize>(&mut self) -> Result<[u8; N], NcStatus> {
        let Some(scope @ Scope::Open) = self.scopes.last_mut() else {
            return Err(NC_E_INVALID_ARG);
        };
        let end = self.offset + N;
        let bytes = self.bytes.get(self.offset..end).ok_or(NC_E_INVALID_ARG)?;
        self.offset = end;
        *scope = Scope::Complete;
        Ok(bytes.try_into().unwrap())
    }
}

impl Drop for Reader {
    fn drop(&mut self) {
        SOURCE_DROPS.with(|count| count.set(count.get() + 1));
    }
}

macro_rules! unsupported {
    ($($name:ident($($argument:ident: $type:ty),*) -> $out:ty;)*) => {$ (
        fn $name(&mut self, $($argument: $type),*) -> Result<$out, NcStatus> {
            $(let _ = $argument;)*
            Err(NC_E_INVALID_ARG)
        }
    )*};
}

impl IDeserializer for Reader {
    fn enter_value(&mut self) -> Result<(), NcStatus> {
        if self.scopes.len() >= self.limits.depth {
            return Err(NC_E_OUT_OF_RANGE);
        }
        self.limits.values = self.limits.values.checked_sub(1).ok_or(NC_E_OUT_OF_RANGE)?;
        match self.scopes.last_mut() {
            Some(Scope::Sequence(remaining)) if *remaining != 0 => *remaining -= 1,
            None if !self.started => self.started = true,
            _ => return Err(NC_E_INVALID_ARG),
        }
        self.scopes.push(Scope::Open);
        Ok(())
    }

    fn leave_value(&mut self) -> Result<(), NcStatus> {
        match self.scopes.pop() {
            Some(Scope::Complete) => Ok(()),
            _ => Err(NC_E_INVALID_ARG),
        }
    }

    fn begin_sequence(&mut self) -> Result<u32, NcStatus> {
        let count = self.deserialize_u32()?;
        if count as usize > self.limits.elements {
            return Err(NC_E_OUT_OF_RANGE);
        }
        *self.scopes.last_mut().unwrap() = Scope::Sequence(count);
        Ok(count)
    }

    fn end_sequence(&mut self) -> Result<(), NcStatus> {
        let Some(scope @ Scope::Sequence(0)) = self.scopes.last_mut() else {
            return Err(NC_E_INVALID_ARG);
        };
        *scope = Scope::Complete;
        Ok(())
    }

    fn deserialize_u8(&mut self) -> Result<u8, NcStatus> {
        Ok(self.scalar::<1>()?[0])
    }

    fn deserialize_u32(&mut self) -> Result<u32, NcStatus> {
        Ok(u32::from_le_bytes(self.scalar()?))
    }

    fn finish(&mut self) -> Result<(), NcStatus> {
        FINISHES.with(|count| count.set(count.get() + 1));
        if !self.started || !self.scopes.is_empty() {
            return Err(NC_E_INVALID_ARG);
        }
        match &self.bytes[self.offset..] {
            [] => Ok(()),
            [0xff] => Err(NC_E_OUT_OF_MEMORY), // controlled provider failure after a complete root
            _ => Err(NC_E_INVALID_ARG),
        }
    }

    fn fail(&mut self, status: NcStatus, _: NcCopyFromBufferOffset<'_, u8>) -> Result<(), NcStatus> {
        REPORTS.with(|count| count.set(count.get() + 1));
        Err(status)
    }

    unsupported! {
        deserialize_unit() -> (); deserialize_bool() -> bool;
        deserialize_u16() -> u16; deserialize_u64() -> u64;
        deserialize_i8() -> i8; deserialize_i16() -> i16; deserialize_i32() -> i32; deserialize_i64() -> i64;
        deserialize_f32() -> f32; deserialize_f64() -> f64;
        string_len() -> u32; copy_string(output: NcOutputWriter<'_, u8>) -> u32;
        option_present() -> bool; begin_record(maximum: u32) -> u32;
        field(name: NcCopyFromBufferOffset<'_, u8>) -> bool; end_record() -> ();
        begin_map() -> u32; end_map() -> ();
        variant_is(index: u32, name: NcCopyFromBufferOffset<'_, u8>) -> bool;
    }
}

fn event(kind: char, version: u32) {
    EVENTS.with_borrow_mut(|events| events.push((kind, version)));
}

/// Leaves and parents are inert owners. Their destructors never recurse.
#[neocogi_com_sdk::com_object(IObjectChildren)]
struct Owner(u32);
impl IObjectChildren for Owner {
    fn count(&self) -> Result<u32, NcStatus> {
        Ok(self.0)
    }
    fn get(&self, _: u32) -> Result<ComArc<IUnknown>, NcStatus> {
        Err(NC_E_OUT_OF_RANGE)
    }
}
impl Drop for Owner {
    fn drop(&mut self) {
        event('d', self.0);
    }
}

#[neocogi_com_sdk::com_object(IPersistenceFactory)]
struct Recipe;
impl IPersistenceFactory for Recipe {
    fn validate(&self, version: u32, state: NcCopyFromBufferOffset<'_, u8>, _: u32) -> Result<(), NcStatus> {
        assert_eq!((state.offset(), state.as_slice()), (0, [42].as_slice()));
        assert_ne!(SOURCE_DROPS.with(Cell::get), 0);
        assert_eq!(SOURCE_DROPS.with(Cell::get), FINISHES.with(Cell::get));
        event('v', version);
        if version == u32::MAX { Err(NC_E_INVALID_ARG) } else { Ok(()) }
    }

    fn restore(&self, version: u32, _: NcCopyFromBufferOffset<'_, u8>, children: Option<ComRef<'_, IObjectChildrenAbi>>) -> Result<ComArc<IUnknown>, NcStatus> {
        event('b', version);
        if version == u32::MAX - 1 {
            return Err(NC_E_BUSY);
        }
        if let Some(children) = children {
            let count = children.count()?;
            assert_ne!(count, 0);
            if version == 10 && count == 2 {
                for (index, id) in [(0, 11), (1, 12)] {
                    assert_eq!(children.get(index)?.query::<IObjectChildrenAbi>()?.count()?, id);
                }
            }
        }
        Ok(ComArc::new(Owner(version)))
    }
}

/// Opens the next positional record in NCB-v1, which has no close bytes.
fn record(bytes: &mut Vec<u8>, version: u32, children: u32) {
    bytes.extend(4u32.to_le_bytes());
    bytes.extend(16u32.to_le_bytes());
    bytes.extend(KIND.to_uuid_bytes());
    bytes.extend(version.to_le_bytes());
    bytes.extend(1u32.to_le_bytes());
    bytes.push(42);
    bytes.extend(children.to_le_bytes());
}

pub(super) fn exercise() {
    let runtime = crate::initialize_runtime();
    // SAFETY: The descriptor is linked into the host test binary.
    unsafe { runtime.register_plugin_descriptor(plugin_descriptor()) }.unwrap();
    let mut registry = FactoryRegistry::new(&runtime).unwrap();
    registry.register(KIND, ComArc::new(Recipe)).unwrap();
    let api = unsafe { &*crate::initialize_process().persistence };
    let mut context = core::ptr::null_mut();
    let factory = ComArc::<IPersistenceFactoryAbi>::new(Recipe);
    // SAFETY: This thread creates the context and registers a live shared factory.
    unsafe {
        assert_eq!((api.create_context)(&mut context), NC_OK);
        assert_eq!((api.register_factory)(context, KIND, factory.as_raw_lender()), NC_OK);
    }

    let mut chain = b"NCB\x01".to_vec();
    for version in 0..DEPTH {
        record(&mut chain, version, u32::from(version + 1 != DEPTH));
    }
    let mut limits = Limits {
        objects: DEPTH as usize,
        depth: DEPTH as usize,
        ..Limits::default()
    };
    limits.binary.depth = 2 * DEPTH as usize + 4;
    assert_eq!(registry.restore_object_tree_with_limits(&chain, limits).unwrap_err(), NC_E_INVALID_ARG);
    ENABLED.with(|enabled| enabled.set(true));

    let call = |bytes: &[u8], limits, expected| {
        let mut out = NcRawSharedOwner {
            view: ComRaw {
                object: core::ptr::dangling_mut(),
                vtable: core::ptr::dangling(),
            },
            ownership: core::ptr::dangling(),
        };
        // SAFETY: The byte range and writable slot outlive the synchronous call.
        assert_eq!(
            unsafe { (api.restore_object_tree)(context, bytes.as_ptr(), bytes.len(), limits, &mut out) },
            expected
        );
        if expected == NC_OK {
            // SAFETY: A successful call transferred exactly one live root.
            drop(unsafe { ComArc::<IUnknown>::from_raw_owned(out) }.unwrap());
        } else {
            assert!(out.is_null());
        }
    };
    let take_events = || EVENTS.with_borrow_mut(core::mem::take);
    chain.push(0xff);
    call(&chain, limits.into(), NC_E_INVALID_ARG);
    assert!(take_events().is_empty());
    assert_eq!(SOURCE_DROPS.with(Cell::get), 1);
    assert_eq!(FINISHES.with(Cell::get), 1);
    chain.pop();
    call(&chain, limits.into(), NC_OK);
    assert_eq!(SOURCE_DROPS.with(Cell::get), 2);
    assert_eq!(FINISHES.with(Cell::get), 2);
    let events = take_events();
    assert!(events[..DEPTH as usize].iter().copied().eq((0..DEPTH).map(|id| ('v', id))));
    assert!(
        events[DEPTH as usize..]
            .iter()
            .copied()
            .filter(|(kind, _)| *kind == 'b')
            .eq((0..DEPTH).rev().map(|id| ('b', id)))
    );

    let mut branch = b"NCB\x01".to_vec();
    for (version, children) in [(10, 2), (11, 0), (12, 2), (13, 0), (u32::MAX, 0)] {
        record(&mut branch, version, children);
    }
    let last_version = branch.len() - 13; // Revision and the one-byte state and child sequences.
    let preflight = [10, 11, 12, 13];
    call(&branch, limits.into(), NC_E_INVALID_ARG);
    assert!(take_events().into_iter().eq(preflight.into_iter().chain([u32::MAX]).map(|id| ('v', id))));
    branch[last_version..][..4].copy_from_slice(&(u32::MAX - 1).to_le_bytes());
    call(&branch, limits.into(), NC_E_BUSY);
    let built = [('b', 11), ('b', 13), ('b', u32::MAX - 1), ('d', 13), ('d', 11)];
    assert!(
        take_events()
            .into_iter()
            .eq(preflight.into_iter().chain([u32::MAX - 1]).map(|id| ('v', id)).chain(built))
    );
    branch[last_version..][..4].copy_from_slice(&14u32.to_le_bytes());
    call(&branch, limits.into(), NC_OK);

    // A wrong UUID sequence length is a facade failure only after root admission.
    let mut bad_uuid = bytes();
    assert_eq!(bad_uuid, {
        let mut leaf = b"NCB\x01".to_vec();
        record(&mut leaf, 1, 0);
        leaf
    });
    bad_uuid[8..12].copy_from_slice(&15u32.to_le_bytes());
    call(&bad_uuid, Limits { objects: 0, ..limits }.into(), NC_E_OUT_OF_RANGE);
    call(&bad_uuid, limits.into(), NC_E_INVALID_ARG);
    assert_eq!(REPORTS.with(Cell::get), 0);
    assert_eq!(SOURCE_DROPS.with(Cell::get), 7);
    assert_eq!(FINISHES.with(Cell::get), 5);
    // SAFETY: There are no in-flight uses of this test-owned context.
    unsafe { (api.destroy_context)(context) };

    let mut source = Reader::create(&bad_uuid, limits.binary).unwrap();
    assert_eq!(Deserializer::new(source.as_com_mut()).deserialize::<SavedObject>(), Err(NC_E_INVALID_ARG));
    assert!(REPORTS.with(Cell::get) > 0, "the authoring facade still requests diagnostics");
}
