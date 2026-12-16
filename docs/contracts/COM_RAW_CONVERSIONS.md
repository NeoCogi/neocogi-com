# Raw COM pointer conversions and ownership

ABI v4 keeps a three-word shared header for every shared allocation, a one-word
boxed metadata prefix and four-word `NcObjectTypeInfo`. Shared owner and raw borrow records carry the object and selected method table. Rebuild hosts and
implementations from the same SDK revision. [Current ABI authorities](../abi.md#abi-identities-and-versions)

## Ownership is a precondition

The allocation's construction and the declared slot establish ownership. A
shared header counts strong and weak owners. A boxed prefix locates immutable
implementation metadata. Neither carries a runtime ownership tag. An unsafe raw
producer supplies the declared backing and keeps its code live even when the
receiver rejects the proposed method table's identity.

| Operation | Caller or producer obligations | Checked behavior |
| --- | --- | --- |
| Shared owner transfer | A complete `NcRawSharedOwner` transfers one strong reference on the original common shared header. | Check pair shape and exact method identity. Adopt one transferred credit on success and release a complete rejected record through its original header. |
| Shared owner parameter | The owner behind `NcRawSharedBorrow<I>` provides live shared backing and retains the supplied table through any retained owner. | Generated `SharedBorrow::try_from_raw` checks both words and the exact signed interface. The borrow adds zero credits. A later retain adds one independent owner. |
| Boxed owner parameter | The owner behind `NcRawBoxedBorrow<I>` keeps the genuine box and its exact callable table live through the call. | Generated `BoxBorrow::try_from_raw` checks both words and the signed interface, preserving the existing pair for the borrow. |
| Shared weak transfer | A present `NcSharedWeakRaw` transfers one genuine weak credit on its original `NcSharedLifetimeState`. | [`testing::try_weak_from_raw`](../../crates/core/src/testing.rs) admits an exact signed interface and releases a rejected present credit through the original header. |
| Weak owner parameter | The caller's weak credit keeps the genuine shared control and metadata live, even after expiration. | Generated `WeakBorrow::try_from_raw` checks presence. The exact `IUnknown` path uses the allocation's slot-zero contract. Other markers use signed catalog lookup. It acquires no new credit and does not promote. |
| Aggregate shared and weak borrows | The application supplies the corresponding raw aggregate wire representation and authority. | Typed aggregate decoding uses `NcSharedBorrow` or `NcSharedWeakBorrow`. The standalone raw adapter helpers in `testing` are available for fixtures with `test-support`. |
| Checked boxed raw import | A complete pair transfers a genuine boxed allocation with a readable table. | Check pair shape and both incoming and canonical identity. Release a complete rejected transfer through boxed allocation metadata. |
| Checked raw borrow import | The live borrow source grants the requested access if identity matches. | Check shape and exact signed interface. The table selects dispatch within the lifetime of that borrow. Acceptance and rejection both leave ownership untouched. |
| Typed handle or matched callback | Construction, an existing owner or the unsafe matched native contract. | Operate on the declared backing directly. |

Wrong-policy tokens violate the producer contract. Do not classify them using
metadata or function addresses. A checked raw import with a null word
returns `NC_E_POINTER` without dereferencing its pointers or changing ownership.
A borrowed enum slot checks its tag before reading the selected case. A
borrowed case then checks the two pointer words and exact interface. An owning result checks its tag before taking the active shared owner.
Successful typed handles keep both pointer words
non-null through cloning, reborrowing and encoding. At a checked raw boundary,
check both words once, then use the non-null pair for the exact identity check
and the ownership operation. The shape check establishes only which words are present.

`ComWeak::from_raw` adopts a present transfer whose producer has already
established the exact signed interface. The checked `test-support` fixture
`testing::try_weak_from_raw` also accepts a genuine transfer for a missing
or stale proposed interface, including after the value has expired. The
producer keeps the original metadata and cleanup code usable through
release of that credit and supplies the signed permissions of any accepted
owner.

## Interface validation is independent

The allocating module stores its `IUnknown` vtable at `type_info.interfaces[0]`.
A bound factory erases its owner by taking that table from the original allocation.
An independent raw producer can call `NcFactoryResult::check_raw` before
publishing a bound result, or `try_into_raw_owner` to take the checked credit.
Both reject incomplete pairs and release a complete rejected transfer once.
An exact `IUnknown` weak query increments only the weak count, including after expiration.
Promoting a live root weak owner acquires one strong credit and uses slot zero.
General shared selection resolves the full IID and digest in the original allocation's
table array without retaining. An owning query retains once after success. A support
check stops at lookup. Checked shared adoption preserves the incoming callable
table. Its exact identity must be present in the allocation's table array, including
when the producer supplies an alternate exact table. An exact same-interface
query keeps that callable table and changes only ownership.
Its last strong release destroys the original concrete value regardless of
which table accompanied that owner.

### Checked boxed transfers

> [!CAUTION]
> **🛑 Never pass a fabricated pair to an unchecked owner constructor or a vtable slot that requires a valid owner.**
> Either missing pointer violates `ComBox::from_raw`'s safety contract.
> Even two non-null pointers can dangle, and copying a live owner's addresses
> cannot create a second owner. Using such a pair as an owner can cause
> **undefined behavior**, including a double free. Move the `ComBox` into the
> generated method. The example below calls the checked converter directly.

`ComBox::new` constructs an owner whose private object and vtable fields are both
`NonNull`. Moving the box into a generated method transfers those same two
addresses in a by-value owning parameter. A half-null pair can be written directly as a
`ComRaw` because each of its pointer fields can be set independently. For example,
this code deliberately changes a copy of a valid owner's raw view:

```rust
use neocogi_com::{ComBox, IUnknown, NC_E_POINTER};

fn check_incomplete_raw_pair(owner: &ComBox<IUnknown>) {
    let mut raw = owner.as_raw();
    raw.object = core::ptr::null_mut();
    // SAFETY: An incomplete pair transfers no owner. The check reads neither pointee.
    let result = unsafe { ComBox::try_from_raw(raw) };
    assert_eq!(result.err(), Some(NC_E_POINTER));
}
```

The original owner still holds its object and table. The checked conversion returns
an error before constructing a second box. `ComBox::from_raw` requires an already
valid, uniquely owned transfer. Calling it on this example would violate its
safety contract. The generated safe caller always starts with a real box.

A checked boxed owner validates the incoming table's exact identity and the
allocation's interface tables separately, then takes the vtable listed by the implementation.
Equivalent copied tables with the same identity are allowed. A matching
incoming table alone cannot establish which interfaces the object supports.

Generated calls move each box by value. Rust drops every unconsumed owning
parameter on early return. Forwarding and storing the box preserve its table.
`ComBox::from_raw` requires the caller to establish both words, exact
identity, boxed backing and custody. It preserves those words directly.
Generated method tables live in the implementation's image, which must stay loaded
while the box can call them. An unsafe producer that supplies its own table
to `from_raw` must keep that table live too. For example, returning such a
box with a pointer to a function-local table leaves a dangling vtable when
the function returns.
[By-value boxed arguments](../abi.md#by-value-boxed-arguments)

## Destruction and weak retention

Boxed release consumes the sole owner after its borrows end. The allocating
implementation destroys the value and frees its storage. Native callers uphold owner
uniqueness and joint access rules for the receiver, arguments and result borrows.

Weak promotion acquires a nonzero strong count before exact lookup. Zero is
terminal and takes precedence over interface negotiation. Failed lookup drops
the acquired owner and can start final destruction while the calling weak is
still borrowed. The implicit weak reference retains storage through destruction.
The allocating module frees storage on final weak release. Retains remain
bounded and exhaustion terminates before an uncounted owner can reach a caller.

Copy any cleanup callbacks needed before invoking them. Rust references into
storage must end before it is destroyed or freed. [Lean models](../../proof/README.md)
