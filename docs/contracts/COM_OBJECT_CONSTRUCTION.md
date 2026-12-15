# Ordinary COM object construction

`#[com_object]` constructors accept fully initialized Rust values. An object is
never exposed through a weak handle before its value exists. Weak self identity
for event delivery is private factory wiring, not a reason for cyclic allocation.

## Reading a saved object

By default a concrete `#[com_object]` implements `Persisted`. The macro writes
and reads the same fields. It initializes skipped fields with `Default` and
constructs a complete Rust value. With `after_deserialize = Self::rebuild`,
a function of type `fn(&mut Self) -> Result<(), NcStatus>` runs on that value
before owner allocation. It may compute caches or reject a value already safe
to drop. It must preserve saved fields, keep the object private and leave
deferred weak slots alone. The host binds them after all owners exist.

Use `persist = false` for live resources with no saved representation.
The application explicitly registers a shared or boxed constructor for each
persisted class it uses. When a native constructor also needs a live service,
it can decode the record with `reader.read_value::<T>()` and obtain a service
from `reader.construction_context()` before allocation. See the
[plugin example](../../examples/com-plugin/src/lib.rs).

A bare Rust field of type `T` uses `T::TYPE` for its inline definition, even
when `T` implements COM interfaces. Its enclosing object owns that value
directly. `ComArc<I>` saves a reference to a shared definition, `ComBox<I>`
saves an exclusive object inline and `WeakSlot<I>` saves a weak reference to
an owned target. The class GUID comes from the owner's class table.
No private Rust layout crosses a COM call.

## Construction and exposure

| Ownership | Interface owner constructor |
| --- | --- |
| Shared | `ComArc::<I>::new(value)` → `ComArc<I>` |
| Exclusive | `ComBox::<I>::new(value)` → `ComBox<I>` |

Each constructor allocates once and selects the exact non-null table from the
implementation's static table array during compilation. After initializing the storage
with the matching lifetime header and supplied value, it publishes the owner
with that table and the original non-null allocation address. The expected
owner type can select the interface.

```rust
let widget: ComBox<IWidgetSharedAbi> = ComBox::new(Widget::new());
let borrowed = widget.query_ref::<IWidgetAbi>()?;
borrowed.draw();
let local: ComBox<IWidgetAbi> = widget.upcast();
```

Here `IWidget` is a declared base of `IWidgetShared`. The borrow leaves the
Shared owner available. The upcast consumes it, keeps the allocation, and
selects the Local base. Rust rejects `local.query::<IWidgetSharedAbi>()` at
compile time even though the allocation still implements that interface.
Constructing `ComBox<IUnknown>` explicitly selects
the universal Local interface. The Rust compiler checks the selected
interface's `Send` and `Sync` requirements on the concrete value. A full build
also checks exact interface membership when instantiating the constructor.

A factory that needs a weak source identity performs these steps:

1. Validate application input and acquire the selected receiver.
2. Allocate a complete value with a valid empty event destination.
3. Obtain the weak source interface, then connect the destination using
   application-owned state shared with the implementation. Shared interface owners
   supply weak identities. Boxed owners supply borrows from the live owner.
4. Expose the capability only after that wiring succeeds.

The temporary empty destination belongs to private construction, not an
application-visible initialization phase. No callback or external capability
may observe the object between allocation and connection. The factory-selected
receiver remains fixed after exposure. A later construction error drops the
initialized value normally, releases its receivers, and expires saved weak
identities; no provisional weak owner or rollback publication protocol exists.

## Observer connections

A factory can connect application-defined observers after allocating a fully
initialized object and before returning its public interface. Obtain weak identity
through the selected ownership policy, then fill the private field shared by the factory and implementation. The [host/plugin example](../../examples/com-plugin/README.md)
uses ordinary COM interfaces for notifications and keeps its queue in the host.

## Value and allocation lifetime

The common shared header counts strong and weak references for the allocation.
Each strong facet holds the original allocation address and its selected method
table. The allocation header supplies the implementation metadata and cleanup
callbacks. Final strong release destroys the complete value, and the implicit
weak reference retains storage through the destructor. A box has one owner
and can return borrows of its value. The boxed prefix supplies its implementation metadata.
After its borrows end, implementation-local callbacks destroy the value once and
deallocate the original storage.

## Typed storage and implementation proof

The generated `ComObject` contract supplies exact tables, threading evidence
and storage recovery for shared receivers. Boxed implementations additionally
supply `ComExclusiveObject`, which recovers an exclusive target borrower.
The caller and every input must satisfy the declared liveness and aliasing
rules. The generated implementation bound checks mutable slots throughout the
interface's inheritance graph.

Typed storage keeps the private payload aligned and includes a
`MaybeUninit<T>` slot so storage release cannot drop the value twice. Only the
implementation's generated thunks recover its stored Rust type for dispatch.

See the [typed lifetime contracts](COM_RAW_CONVERSIONS.md) and
[ABI specification](../abi.md) for raw ownership, reborrowing and interfaces.
