# Ordinary COM object construction

`#[com_object]` constructors accept fully initialized Rust values. An object is
never exposed through a weak handle before its value exists. Weak self identity
for event delivery is private factory wiring, not a reason for cyclic allocation.

## Construction and exposure

| Ownership | Interface owner constructor | Concrete local owner constructor |
| --- | --- | --- |
| Shared | `T::from_value(value)` → `ComPtr<IUnknown, T::Threading>` | `T::into_local(value)` → `LocalCom<T>` |
| Exclusive | `ComBox::<I>::new(value)` → `ComBox<I>` | Prepare the concrete `T` before boxing. |

Each constructor allocates once, owns the supplied value, and uses the same
lifetime and borrow rules as every interface projection. The boxed constructor
selects the exact table from the concrete provider's static catalog during
the build. It can infer the interface from the expected type.

```rust
let widget: ComBox<IWidgetSharedAbi> = ComBox::new(Widget::new());
let borrowed = widget.as_com_ref().into_thread_local();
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
also checks exact catalog membership when instantiating the constructor.

A factory that needs a weak source identity performs these steps:

1. Validate application input and acquire the selected receiver.
2. Allocate a complete value with a valid empty event destination.
3. Obtain the weak source interface, then connect the destination using checked
   concrete access or the existing owning record. Shared interface owners can
   supply weak identities. Boxed owners supply loans from the live owner.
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
through the selected ownership policy, then finish private wiring through checked
local access. The [host/provider example](../../examples/com-plugin/README.md)
uses ordinary COM interfaces for notifications and keeps its queue in the host.

## Value and allocation lifetime

Both storage policies publish a complete initialized value. Shared ownership
counts strong and weak references. The implicit weak reference retains
storage through the destructor. A box has one owner, which can lend from
its value. Its destructor runs after those loans end. Provider-local
callbacks destroy the value once and deallocate the original storage.

## Typed storage and implementation proof

The generated `ComObject` contract supplies exact tables, threading evidence
and storage recovery for shared receivers. Boxed implementations additionally
supply `ComExclusiveObject`, which recovers an exclusive target borrower.
The caller and every input must satisfy the declared liveness and aliasing
rules. The generated provider bound checks mutable slots throughout the
interface's inheritance graph.

`LocalCom<T>` derives concrete shared access from its live strong owner. The
owning boxed interface lends shared or exclusive method access. Constructing
raw pointers or querying foreign interfaces provides no proof of the concrete
Rust type. Typed storage keeps the private payload aligned and includes a
`MaybeUninit<T>` slot so storage release cannot drop the value twice.

See the [typed lifetime contracts](COM_LIFETIME_ADMISSION.md) and
[ABI specification](../abi.md) for raw ownership, reborrowing and interfaces.
