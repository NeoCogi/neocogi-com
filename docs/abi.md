# COM ABI v4 (WIP)

**SDK 0.5.0-wip-alpha.1 uses ABI v4 while the ABI is WORK IN PROGRESS (WIP).**

`NC_COM_ABI_VERSION` is the sole native compatibility version. It covers shared
layouts, callback signatures, and ownership contracts. It stays at 4 during WIP,
including through incompatible development changes. Matching headers alone
cannot distinguish such drafts. After every ABI change, rebuild the host, all
plugins and implementations, and all generated consumers from the same source
revision. A version change or release freeze requires
explicit maintainer direction. After freeze, incompatible ABI changes advance
the version.

Report every ABI change in the task conversation under **🟥 ABI v4 WIP change**.
List each changed layout, signature, or contract and state what must be
regenerated and rebuilt.

This is an ABI between Rust binaries. The host can be built with Rust compiler
version X and the plugin with version Y. X and Y may match or differ. The C
calling convention and documented C layouts define the boundary on a matching
target. The parties use the same SDK revision and generated contracts and
uphold the types, lifetimes, and ownership declared by those contracts.
Each compiler keeps its private Rust layouts inside its binary.

Published SDK 0.4.0 uses [ABI v3](https://github.com/NeoCogi/neocogi-com/blob/v0.4.0/docs/abi-v3.md).
Published SDK 0.3.0 uses [ABI v2](https://github.com/NeoCogi/neocogi-com/blob/v0.3.0/docs/abi-v2.md).
The [ABI v1 specification](https://github.com/NeoCogi/neocogi-com/blob/v0.1.0/docs/abi-v1.md)
is available at its release tag.

See [persistence and diagnostics](#persistence-and-diagnostics) for typed graph
save and restore, shared and inline boxed roots, and codec output ownership.

## ABI identities and versions

The public C-shaped definitions in [neocogi-com](../crates/core/src/lib.rs)
specify the layouts. The loader reads only supported prefixes before borrowing
complete records or invoking callbacks. It does not authenticate trusted native code.
Opening an image may still execute its initializers and descriptor getter.

| Identity or version | Current authority and purpose |
| --- | --- |
| Native ABI | NC_COM_ABI_VERSION == 4, checked in the plugin descriptor and host bundle |
| Native header marker | `NCBA` (`0x4e434241`), fixed from ABI v4 onward |
| Native getter | `nc_get_plugin_descriptor`, fixed C signature and descriptor header |
| Interface contract | IID plus exact 32-byte ABI signature. NCIDL hashes `NC_COM_ABI_VERSION` and the declared native contract. |
| Inspection JSON | Schema 14, the saved document format. Records the advertised native ABI version. |
| NCB format | Version 1; independent of live object ownership and lifetime layout |

Live method/vtable dispatch, checked recursive
value wires, caller-owned persistence contexts and the separate service tables
retain their existing roles. Interface GUIDs remain nominal. The signature
covers by-value boxed inputs, borrow permissions, result lifetime form, and
threading evidence. NCB-v1 documents keep their format. The built-in
serialization plugin selects `ncb` by default and offers `json` when enabled.
No Rust trait object, container layout, application value or unwinding crosses
a C boundary. The application links one host owner and supplies its tables
through nested plugins.

NCIDL derives signatures from the ABI version and the canonical contract bytes.
The signature covers the producer's obligation to supply valid elements in
readable inputs and in the reported prefix of successful outputs. This also
applies when a generic borrow becomes a buffer after substitution. The
compiler uses fixed hash labels and has no separate signature version. Regenerating signatures can change saved
class GUIDs when persisted Arc, Weak or Box fields include a changed interface
signature. Use the existing historical reader registration when those older
files must load.

The [plugin migration guide](guides/ABI_MIGRATION.md) maps earlier headers,
metadata, raw tokens and bootstrap names to this development contract.

## Interface identity and calls

The bundled `ComOption<T>` and `ComResult<T, E>` use the handwritten generic
Rust types supplied by Core and re-exported by the SDK. Their C records use an
`i64` tag and a union with the active payload. Each closed declaration has
its own IDL GUID and signature. Copied values, borrowed values, and buffer
elements use the identity of that declaration. Conversions to and from
the corresponding standard Rust enums move only the active payload. Only the
bundled `ComResult<T, Status>` at the root of a method return declares that
the Rust caller can recover from a failed call.

A concrete Rust type implements an interface by supplying its methods. A factory is an object that constructs other objects. A plugin is the module that exports a descriptor and a factory entry point. Host code can implement interfaces too.

Every owned COM object implements `IUnknown`, the base interface. Its ID is
reserved. Its vtable prefix contains the interface identity and has no callable methods.
NCIDL rejects another interface that claims this ID.

`NcObjectTypeInfo::interfaces` points to an array of vtable pointers, one per
interface the object implements. `interface_count` is its length. The allocating
implementation puts its `IUnknown` vtable at index zero. For example, an object
implementing `IFaceA` and `IFaceB` can supply `[IUnknown, IFaceA, IFaceB]`.
Each view carries the same object address and selects a different vtable.
A handle can also carry an equivalent table at another address. When an
operation requests the implementation's own `IUnknown` vtable it loads `interfaces[0]`.

Other table entries can appear in any order. Each interface IID has one full
ABI digest. An exact lookup returns the implementation's table, `NC_E_ABI_VERSION` for
a known IID with a different digest, or `NC_E_NOINTERFACE` for a missing IID.

In Rust, `ComInterface::INTERFACE_ID` supplies both fields. The native vtable
prefix points to that pair. Read `.iid` or `.abi_signature` on
the pair when a caller needs one field.

Every generated interface has a Rust marker, a `#[repr(C)]` method table
and an exact GUID/signature identity. The
marker has no instances in object storage. Method views, shared owner transfers,
and retainable shared borrows use separately declared records with the same two-word layout.

```c
typedef struct NcSharedWeakRaw NcSharedWeakRaw;
typedef struct IUnknownVTable IUnknownVTable;

typedef struct NcRawInterface {
    void *object;
    const IUnknownVTable *vtable;
} NcRawInterface;

typedef struct NcOptionalInterface {
    int64_t tag;
    union {
        uint8_t none;
        NcRawInterface some;
    } payload;
} NcOptionalInterface;

struct IUnknownVTable {
    const NcInterfaceId *interface_id;
};

typedef struct NcRawSharedOwner {
    NcRawInterface view;
} NcRawSharedOwner;

typedef struct NcRawSharedBorrow {
    NcRawInterface view;
} NcRawSharedBorrow;
```

Rust names the generic method view `ComRaw<T>`. Its `object` is the receiver
address and `vtable` selects one method implementation. An owned view uses the
original allocation address. A method borrow can also refer to a header-free
stack adapter while the caller keeps it live and grants access. Ordinary receivers take
`void *object`. Method tables share the identity-only
`IUnknownVTable` prefix. Tables contain no owner offsets and objects contain
no embedded interface headers.

Every successfully constructed `ComArc<T>`, `ComBox<T>`, `ComRef<'_, T>` and
`ComMut<'_, T>` holds a non-null object address and a non-null method table in
`NonNullComRaw<T>`. Typed cloning, reborrowing and encoding a present handle
preserve both non-null words. Optional borrowed interface slots carry an
`i64` tag and a union. Tag zero selects absence, and tag one selects the
exact borrowed pair. Rust's `Option` layout stays internal to Rust.

For generated methods the caller supplies a live receiver, writable and
properly aligned result/count storage where declared, and an actual callback
for a scoped getter. These pointers and any writable buffers respect Rust's
aliasing rules. Result and count slots may start uninitialized.
The caller grants exclusive aligned storage disjoint from each other and
all inputs. Empty buffer data may be null. On ordinary return the provider
has initialized every declared result and count. It never reads their old
contents. For an error only the active error arm is initialized and all
output counts are zero.

A generated ordinary method borrow carries an existing typed `ComRaw<I>` pair. Its producer
supplies the exact view and the lifetime and access declared by the slot.
The receiving side uses those words directly. Checked raw imports check both
initialized words before reading either pointee.

| Input | Outcome | Pointer access and ownership |
| --- | --- | --- |
| Optional borrow tag zero | Absence | Reads no union payload. |
| Optional borrow tag one | Present | Checks the pair and admits the declared exact borrow. |
| Unknown borrowed enum tag | `NC_E_INVALID_TAG` | Reads no union payload. |
| Checked raw import with a null word | `NC_E_POINTER` | Zero pointee reads or ownership effects. |
| Checked raw import with two non-null words | Present pair | Check the exact identity and apply the import's borrow or custody rule. |
| Negative factory status | Return the status | Leave the inactive result unread. Any moved input already transferred at dispatch follows its own slot contract. |

Presence establishes the shape of the two words. The slot producer supplies
live storage, a readable table, signed permissions, and any ownership credit
required by the declaration. Copying the pair copies the addresses only. The
exact identity check reads the common table prefix after checking both pointer words. A
null identity pointer returns `NC_E_POINTER`, a wrong IID returns
`NC_E_NOINTERFACE`, and a different digest returns `NC_E_ABI_VERSION`.
Trusted first-base dispatch can use a physical prefix of a table that
advertises the derived interface's identity.

Unsafe Rust adoption of an already verified pair follows the caller's proof.
`ComArc::from_raw`, `ComBox::from_raw`, and
`ComRef::from_raw` use both words directly. These entry points require a
complete exact pair before the call.

### Directional interface slots

These required owner borrows enter the generated receiver through checked imports.

| Declaration | Native slot | Receiving check |
| --- | --- | --- |
| `&ComArc<I>` | `NcRawSharedBorrow<I>` | Both words are present. The supplied callable table has the exact signed identity and remains the selected view. |
| `&ComWeak<I>` | `NcSharedWeakRaw` | The control pointer is present. Its immutable catalog contains the declared signed identity, with the universal `IUnknown` marker admitted directly. Expired credits are valid. |
| `&ComBox<I>` | `NcRawBoxedBorrow<I>` | Both words are present. The supplied callable table has the exact signed identity and remains the selected view. |

The producer supplies genuine backing of the declared ownership kind and
keeps its owner or weak credit live through the call. The supplied Arc dispatch
table, metadata and code stay live through any owner retained from the borrow.
The receiver borrows that credit without acquiring another and gives the Rust
provider a call-scoped `SharedBorrow`, `WeakBorrow`, or `BoxBorrow`.
A `BoxBorrow` allows shared target access and can come only from a boxed
owner. A `ComRef` supplies shared method access and can also come from
shared ownership or a scoped stack adapter.

Generated owning results write a typed `ComArc<I>`, `ComBox<I>`, or
`ComWeak<I>` into the writable out slot. The native layout is the owner's
two-word pair for shared and boxed results, and one shared control pointer
for weak results. The written value carries the declared exact contract and
transfers one ownership credit. Its recipient preserves the selected view.
For boxes, this includes an exact alternate table supplied by the implementation.
The checked raw boxed adapter looks up the implementation's vtable for the requested interface.

An enum result with an owning case writes an `i64` tag and the active
C payload. If any case borrows from the receiver, the result lifetime is
bound to the receiver across all cases. A single `ComArc<I>` tuple field in an owning
case transfers a strong credit. Unit and copied cases transfer no credit.
Validate the tag before reading the union and take custody of a valid owner
before checking companion output buffers. An ordinary declared error initializes its
own active payload and transfers no success owner.

A bound factory transfers one exact shared owner on any nonnegative status.
The stock host forwards that status and owner directly. Binding checks the
registered IID and digest before the first acquisition. A producer that
accepts a raw owner proposal checks it before it publishes a typed success.
On checked rejection, a complete genuine transfer releases its original
credit. A typed transfer preserves the accepted table, including an alternate
table with the same exact identity.

`ComArc::as_raw_shared_borrow` and `NcRawSharedOwner::as_raw_shared_borrow`
expose the pair as an `NcRawSharedBorrow` without incrementing the strong count.
The producer keeps the owner live during the borrow. Typed aggregate fields
carry already admitted `NcSharedBorrow` and `NcSharedWeakBorrow` representations.
Field decoding to an owner acquires an independent credit from the admitted
pair or weak control pointer.

A direct shared or mutable input provides a live object/table pair for the
call. A mutable pair grants exclusive access across all of the target's
projections. Receiver and argument borrows must jointly obey Rust's aliasing
rules. A direct borrowed result initializes the exact interface pair on
success. The receiver borrow bounds the result. A read result obtained
through a mutable receiver still retains the mutable receiver borrow.

A directional enum with a borrowed case retains its signed `int64_t` tag
and payload union. The variant's zero-based ordinal
selects its active fields. A borrowed case has one tuple field with a live
object/table pair. Its declared interface signs the access and threading
permissions. A copied case uses the ordinary checked representation. The
decoder rejects an unknown tag before reading any payload. It checks both
pointer words and the exact interface in a borrowed case. Borrowed cases
transfer no ownership. An ordinary result can also transfer one strong
`ComArc<I>` in a separate case.

| Direction | Native slot | Lifetime |
| --- | --- | --- |
| Input | Enum passed by value | For the call |
| Ordinary result | Pointer to enum written on return | Tied to the receiver |
| Scoped result | Opaque context and `void (*callback)(void *context, EnumWire value)` | For the callback |

The interface signature covers the selected enum declaration and direction.
Each selected borrowed interface has its own signed threading permission. In `ComOption<&I>`, ordinal zero selects
`None` and ordinal one selects the borrowed pair in `Some`. In
`ComResult<&I, Status>`, either variant is a successful delivery. Only scoped delivery has a
separate native return status.

A scoped implementation keeps the owner or field guard live through one
synchronous ABI callback on the calling thread. Native success delivers the
complete record once, including an application error. A negative native status
requires zero deliveries. The Rust helper runs the user's callback on the
plain value or the selected `Ok` payload with a fresh lifetime. For callback
return type `R`, it returns `R` for a plain method and `ComResult<R, NcStatus>`
for a fallible method. An error skips the user's callback. The implementation
instantiates its generic continuation with a private completion value from
the same invocation. The borrow cannot escape the callback, and any workers
using it must join before it returns. Neither callback may unwind across the ABI.

### Explicit method results

An ordinary generated NCIDL method returns **void**. For a non-unit
declaration append exactly one pointer to its complete wire representation
after all parameters. The receiver stays an opaque mutable pointer. Signed
access and a live grant determine whether the method can mutate the target.

| NCIDL output | Ordinary native destination | Meaning on return |
| --- | --- | --- |
| Omitted or `()` | None | Completed call |
| `T`, including a fixed array | `*mut W` | One complete value in declaration order |
| `Status` | `*mut NcStatus` | The declared data, including negative values |
| Option or other enum | `*mut EnumWire` | Tag and exactly the selected case |
| Bundled `ComResult<T, Status>` | `*mut ValueResult<W, NcStatus>` | Either Ok or Err, even when T is unit |
| Borrow or owner | `*mut W` | Declared exact view with its lifetime or transferred credit |

`W` denotes the wire for this position. For example, the slot for
`fn get(&self) -> [CountAtom; 100000];` takes a pointer to a single fixed
array wire. There is no length argument or partial write. A fixed array
on a live wire must have positive length, including inside a tagged success
or a nested field. The compiler reports `EIDL101` for an empty fixed array
in these positions. Stored-only arrays can be empty. A variable-length
slice can have zero elements.

The following Rust example isolates one scalar slot from its table.

```rust
use core::{ffi::c_void, mem::MaybeUninit};

unsafe extern "C" fn get_count(this: *mut c_void, ret: *mut u32) {
    // SAFETY: this example pairs a live u32 receiver with a fresh destination.
    unsafe { ret.write(*this.cast::<u32>()) }
}

let mut count = 42u32;
let this = core::ptr::from_mut(&mut count).cast();
let mut ret = MaybeUninit::<u32>::uninit();
// SAFETY: the two slots are disjoint. Normal return initializes ret.
let value = unsafe {
    get_count(this, ret.as_mut_ptr());
    ret.assume_init()
};
assert_eq!(value, 42);
```

The wire is caller-owned. A handwritten provider must initialize the active
storage before returning. Reading an unwritten result is invalid and cannot
be detected in general. Ignore padding and inactive payloads. Large values
can still require stack space and Rust moves inside either module.

`ValueResult<W, E>` has an `int64_t` tag followed by a C-aligned union.
Tag 0 selects W and tag 1 selects E. Unit success stores a zero byte.
The Rust carrier uses `ManuallyDrop` arms, has no destructor and is Copy
only for two Copy arms. Inspect the tag first. An unknown tag at a checked
boundary yields `NC_E_INVALID_TAG`. Borrow large copied payloads in place.
Take a transferred arm once. A shared owner in an explicit success uses
`NcRawSharedOwner`. Stored borrowed handles have separate acquisition rules.

Only the **outer bundled** `ComResult<T, Status>`, identified by binding
after substitution, declares recoverable failure. The implementation and
caller see `ComResult<T, NcStatus>`. Preserve a declared Err verbatim, even
zero or a positive status. An adapter failure produces Err and maps a
nonnegative internal error to `NC_E_INVALID_ARG`. A nested result, a local
look-alike or a result with another error type is ordinary data. Its cases
all permit output publication.

- Before dispatch, prepare all inputs and writable storage. On local failure
  the caller drops any moved owners. After dispatch the provider owns all
  moved boxes, including on early rejection. Body side effects stand.
- On an ordinary fallible call, input rejection, guard refusal and encoding
  failure must initialize Err before returning. Keep all counts zero.
  Stack-backed serialization and persistence methods follow this rule,
  including inherited methods. A busy gate writes `Err(NC_E_BUSY)`.
- A plain implementation must deliver for every valid call. Custom receiver
  hooks must admit valid borrows for *every* such slot, including inherited
  slots. Keep actual access checks. A detected provider breach, including
  an out-of-domain result, terminates without returning. Never unwind across
  native code or invent a default. Declare a fallible method when refusal is
  part of the implementation's behavior.
- A checked caller rejects invalid preparation before dispatch or invalid
  completion after return. Drop acquired owners and discard all pending
  prefixes before reporting a local Err or panicking at a plain Rust call.
  An ordinary borrowed result cannot accompany writable output buffers.

Only `#[scoped]` methods use the synchronous callback and native status
above. Their callback receives the same declared wire by value. Factory,
descriptor, lifecycle, runtime service and fixed byte/string entry points
retain their own documented protocols.

Tables have the common prefix above. A derived table can embed its first base's
full method table at offset zero. All nested prefixes advertise the actual
outer interface's identity. A borrowed inherited method view keeps the original
pair and uses compatible prefix slots. An owned base projection selects the
exact base table through shared selection and retain or through consuming boxed
selection. The derived table retains its static inherited slots.

Shared selection searches the allocation's interface tables
for the requested exact interface. An owned query retains separately after a
successful lookup. Selection failure acquires nothing. Comparing `object`
tests allocation identity. Comparing both words of a method view tests the
selected projection. GUID and full signature are the contract identity, even
when equivalent method tables have different addresses.

Rust method lookup uses `ComRustInterface::Wrapper`. The generated
`IFooWrapper` borrows an opaque `ComInterfacePointer<IFooAbi>` from the live
handle. The Rust-only wrapper references use zero-length slice metadata.
Inherited lookup borrows the physical table prefix, uses the base
interface's signed permissions and incurs no ownership traffic.

A scoped getter's declaring ABI marker supplies a Rust helper accepting the
same physical first-base inheritance path from a live shared or exclusive borrow. A hidden unsafe
Rust witness certifies the offset-zero prefix and exact declaring marker. The
helper casts the borrowed table pointer for dispatch, preserves its object
address, and uses the synchronous guarded callback. Its native slot, ownership,
status and lifetime rules follow the declaration.

The former `ComClientInterface`, `NcClientPointer`, associated `Client<M>` and
`IFooClient` names have been replaced without compatibility aliases. This is a
Rust source/generated-name change. C layouts, vtable slots, exact IID/signatures,
canonical IDL encoding and NCB-v1 bytes were unchanged by that rename.
Regenerate Rust bindings with the matching SDK.

The loader checks the native ABI before dispatch. Interface signatures also
check each particular callable contract. See the
[storage rationale](contracts/COM_INTERFACE_STORAGE.md) for the
object/table design and its measurement boundaries.

Ordinary IDL declarations derive nominal identity from their exact qualified
names. `#[id("UUID")]` overrides that identity; declaration versions are absent.
Exact SHA-256 signatures detect typed contract changes automatically. Express
semantic distinctions outside the IDL's structural model with distinct named
types or interfaces. The migration removes `#[version(N)]` and the numeric
argument of `#[id(N, "UUID")]` from contract data. Both deprecated spellings
are accepted with source-located `WIDL001` warnings and ignore their integers.
Remove them to clear the warnings; regenerate bindings and rebuild hosts/implementations
together. Old and new generated identities/signatures are incompatible.

The IDL resolver computes the module fingerprint before target Rust compilation. It
covers declaration names and identities, record fields, enum representations and
variants, method order/names/receivers/parameters/returns, inheritance,
threading, referenced declaration identities, and exact dependency revisions.
It then derives each declaration signature from that fingerprint and the
declaration ID. Distinct aggregates keep distinct identities even when they
share a Rust representation. The generated bindings contain the typed layouts,
vtables and completed 32-byte digests. The IDL compiler computes these hashes
during the Cargo build.

When generation selects an external Rust definition, it emits a compile-time
check of that actual type's identity against the resolved declaration. Module
constants cannot establish which types an ordinary facade reexports. Inherited
wrappers and physical table prefixes come from the checked ABI marker's associated
types, so a separately reexported companion cannot change their representation.
These checks add no runtime discovery or registry state; the
[IDL generation contract](contracts/IDL_MODULES.md#shared-idl-sources)
describes their scope.

`ComArc::query` checks both GUID and ABI signature and acquires one owner
of the same allocation. `supports_interface_id` checks the exact table without
retaining. Clone and drop change the common header's strong count once.
`ComRef` supplies shared method access and `ComMut` supplies exclusive access.
Both borrows leave the count unchanged. A `ComMut` can be moved or reborrowed
for shared access.

An ordinary unit method takes no result pointer and returns void.
A scoped getter uses a synchronous callback. Every other ordinary method
initializes its result slot before returning.
Writable buffer arguments can already contain modified bytes on failure. Their
publication rules are described under [Raw output parameter](#raw-output-parameter).
Panics must not cross an `extern "C"` boundary.

The [declared result](#explicit-method-results) governs how Rust callers handle
input preparation, dispatch and completion failures. If preparation fails before dispatch, the caller drops
its moved inputs locally.

Mutable IDL methods lower from `&mut self` and require exclusive access
to the target. That access comes from the live boxed owner or its
reborrow. Locks protecting shared implementation fields and scoped stack
adapters can still reject reentry with `NC_E_BUSY`.

## Signature storage and absence

```c
typedef struct NcAbiDigest {
    const uint8_t (*digest)[32];
} NcAbiDigest;
```

Rust uses `#[repr(C)] struct NcAbiDigest { digest: *const [u8; 32] }`.
This is a thin pointer, not a Rust slice pointer. Null explicitly means no
contract where the enclosing record permits absence. A root factory must have a
present signature; absence returns `NC_E_INVALID_ARG`. An all-zero digest remains
a present digest and must never be interpreted as absent or unchecked.

Generated signatures point to immutable implementation-local static arrays. Modules
stay pinned while metadata/objects can refer to them. Synchronous interface
queries may borrow a caller's `[u8; 32]` for the call only; no implementation may retain
that requested identity pointer. Contents determine equality and hashing, never
addresses. Separate libraries can store the same digest at different locations.

The public static constructor accepts only `&'static [u8; 32]`; incorrect widths
fail compilation. `EMPTY` supplies explicit absence. The unsafe `as_digest`
accessor returns `Option<&[u8; 32]>`; it neither reads a foreign length nor invents
an empty byte slice. Foreign producers must still guarantee readable immutable
storage for all 32 bytes. Pointer shape does not validate arbitrary native memory.

The signature view occupies one pointer word, while backing storage remains
32 bytes. It is not an inline digest or an owning pointer. The checked-in
built-in digests and compiler-emitted declaration digests are fixed contract
identities; comparing their pointer addresses would incorrectly distinguish
equal contracts stored in different libraries.

The public static constructor makes digest width a compile-time obligation:

```rust
use neocogi_com_sdk::{NcAbiDigest, NC_COM_ABI_VERSION};
assert_eq!(NC_COM_ABI_VERSION, 4);
static FIRST: [u8; 32] = [7; 32];
static SECOND: [u8; 32] = [7; 32];
let a = NcAbiDigest::from_static(&FIRST);
let b = NcAbiDigest::from_static(&SECOND);
assert_eq!(a, b); // Content equality across separate backing declarations.
assert!(!a.is_empty());
assert!(NcAbiDigest::EMPTY.is_empty());
```

```compile_fail
use neocogi_com_sdk::NcAbiDigest;
static WRONG_WIDTH: [u8; 17] = [0; 17];
let _ = NcAbiDigest::from_static(&WRONG_WIDTH);
```

## Weak lifetime references

Every shared allocation supports weak ownership. `ComArc::downgrade`
infallibly acquires one bounded weak credit at the original allocation address.
Its immutable interface tables remain available until final weak release. The selected
view's exact IID and digest appear in those tables, including for callable
alternate tables supplied by native producers.

The raw shared weak token contains one opaque allocation address:

```c
typedef struct NcSharedWeakRaw { struct NcSharedLifetimeState *control; } NcSharedWeakRaw;
```

The [lifetime engine](../crates/core/src/lifetime.rs) has a three-word
`NcSharedLifetimeState` with type information, a strong count and a weak count.
A box has a one-word metadata prefix. Both point to the same four-word type
information layout.

```c
typedef struct NcObjectUnknownVTable {
    IUnknownVTable unknown;
    NcGuid type_id;
    const uint8_t *schema;
    size_t schema_len;
} NcObjectUnknownVTable;

typedef struct NcObjectTypeInfo {
    void (*destroy_value)(void *object);
    void (*deallocate)(void *object);
    const IUnknownVTable *const *interfaces;
    size_t interface_count;
} NcObjectTypeInfo;

typedef struct NcBoxedLifetimeState {
    const NcObjectTypeInfo *type_info;
 } NcBoxedLifetimeState;

/* Takes the sole owner supplied by a declared boxed slot after all borrows end. */
static inline void nc_dispose_boxed(NcRawInterface owner) {
    const NcObjectTypeInfo *info =
        ((const NcBoxedLifetimeState *)owner.object)->type_info;
    void (*destroy)(void *) = info->destroy_value;
    void (*deallocate)(void *) = info->deallocate;
    destroy(owner.object);
    deallocate(owner.object);
}
```

The callbacks destroy the initialized value and free the storage in its
allocating binary. The interface table array is immutable and contains one
vtable per IID. Slot zero points to the complete `NcObjectUnknownVTable`
through its exact `IUnknown` prefix. This is required of native and generated
owned producers even for ordinary nonpersistent classes. A null schema
pointer and zero length describe an ordinary class. A nonempty schema names
immutable readable bytes for the lifetime of the class table. The ordinary
Rust `com_object` default hashes `module_path!()`, `::`, and the unraw struct
identifier. Generic instantiations of the same declaration share that GUID.
Function and block names are outside the module path, so distinct same-named
local declarations in one module can share a GUID. Distinct module or struct
names supply different inputs to the ordinary hash. Persisted classes use
their declared saved schema identity. The GUID of a live owner comes from slot
zero of the allocation's type info even when its selected callable table is
another facet or an alternate exact `IUnknown` view. Scoped stack views and
ordinary callable vtable prefixes keep the one-word `IUnknownVTable`.
Ownership follows construction and the declared slot. The type information
carries no ownership tag.

In Rust, `<T as ComObject>::com_typeid()` reads the GUID from
`T::UNKNOWN_VTABLE` before construction. It is available for every owned
class. The Rust helper adds no native slot. A live `ComArc` or `ComBox`
reads the same GUID through its allocation's type information.

Checked adoption validates presence and exact interface identity. An owner
rejected after transfer is released through its declared policy. Shared weak
tokens retain their own shared storage and code until their final release. The
preconditions for each boundary are in the
[lifetime contract](contracts/COM_RAW_CONVERSIONS.md).

A shared `ComWeak<T>` owns one weak reference and occupies one pointer word.
Querying it for its own exact interface or exact `IUnknown` retains one weak
credit at the same control address. Both paths work after target expiration
and need no table lookup. `into_unknown(self)` moves the existing weak credit.
Cloning changes only weak ownership. Promotion acquires a strong owner before
selecting the exact requested interface, and never resurrects a destroyed value.
Rust `ComWeak<T>::upgrade()` returns `Ok(None)` when the strong count is zero.
A live typed handle requests its own exact `T`, which the allocation’s immutable
interface tables contain. Each successful upgrade acquires one strong owner
of that interface on the original allocation. The lower-level selector can be
given an independent interface request. A lookup error there releases the
acquired strong owner, which can itself be the final release.
Allocation addresses remain unique while weak owners prevent storage reuse.

Objects are constructed from completely initialized values. Generated construction
publishes one shared strong owner with an implicit weak storage reference, or one exclusive owner. There is no cyclic initializer, unpublished callable
object, or rollback state exposed by construction. Obtain weak identities after
construction while an owner is available.

Logical closure is separate from destruction. A closed service retained by a
strong owner can still be promoted; its methods enforce closure. Owned queued
facts remain readable after their weak source expires.

## Shared ownership operations

Every shared allocation starts with `NcSharedLifetimeState`, at the same address
all its facets carry. The common engine increments and decrements that header's
atomic counts and looks up exact interface identities in its static interface tables.
The implementation supplies concrete value destruction and storage deallocation through
`NcObjectTypeInfo`. Each cleanup runs in the allocating module.

The Rust lifetime engine operates directly on the common header. Retain
acquires one strong credit, and release consumes one. Final strong release
destroys the concrete value. Final weak release frees the original storage.
The SDK's opt-in `testing` module supplies fixture probes for raw transfers,
selection and reference counts. Its count probes report the count at the
atomic step, capped at `UINT32_MAX`, and return zero for an incomplete record.
With the allocation kept alive, selection returns the implementation's vtable
for the exact interface without retaining. Plain and scoped method borrows
carry the access granted by the live owner or guard.

Suppose a concrete `Face` implements `IReadFace` and `IEditFace` with shared
receivers. Querying from one to the other creates an independent owner of the
same `Face` and may select a different method table. Either owner can perform
the final drop. The destructor and deallocator always receive the original
allocation address. A boxed `Face` may expose a borrowed facet or move its sole owner
and is destroyed through the boxed metadata when that owner drops.

Rust also provides fallible ownership operations for code that handles resource
exhaustion. `ComArc::try_clone`, `ComArc::try_downgrade`, and
`ComWeak::try_clone` acquire exactly one credit on success and return
`NC_E_OUT_OF_RANGE` without a counter change on exhaustion.
`ComArc::into_interface` selects an exact interface and moves the existing
credit. A failed selection releases that credit. `ComArc::try_from_raw`
accepts a complete genuine transfer under its unsafe backing contract. It
preserves a valid incoming view, and a rejected complete view releases its
original credit. Shape failure transfers no credit.

## Allocation and borrowing

The [NCIDL ownership and mutation table](contracts/IDL_MODULES.md#interface-ownership-and-mutation)
maps authored slots to Rust authority and native wire formats. The
[Lean proof and Rust implementation map](../proof/README.md#find-the-proof-from-the-rust-code)
locates the models, Rust bindings and integration tests.

Generated shared-backed implementations expose only actual shared references.
Rust implementations that mutate state through shared receivers synchronize their
fields explicitly. Generated shared storage cannot implement an interface
whose authored or inherited methods need whole-value exclusive access.

Boxed storage contains a fully initialized implementation value and starts with the
typed metadata prefix. All access derives from its sole owner or a live target
borrow. An exclusive borrow suspends the owner's conflicting use for the borrow's
whole lifetime. Once the last borrow ends, the owner can move or be destroyed.
The ordinary boxed path requires no runtime borrow counter. Native callers
must uphold the same liveness, aliasing and provenance contract. Stack format
adapters retain their separate borrow guard.

Generated classes support `ComArc::try_new` or `ComBox::try_new` according
to their declared policy. Allocation refusal returns `NC_E_OUT_OF_MEMORY`
and drops the private Rust value before publication.

## Drop and weak storage

Every successful shared retain records exactly one additional owner. The common
pointer-width counter is bounded by `isize::MAX`. The last available count is
usable and may be decremented normally. Infallible ownership operations and
weak promotion terminate at a non-unwinding boundary on counter exhaustion in
every build profile. A wider
actual count can exceed the capped native diagnostic. Zero is terminal, and
owning operations require genuine live or transferred credits.

Exclusive Drop consumes the owner. It invokes the implementation's value destructor
and then deallocates in the allocating module. Its valid call begins only
after all dependent borrows end. No expired boxed observer remains. Shared
storage retains its implicit weak reference through destruction so weak-to-self
fields can release safely. Final weak release frees storage exactly once.

## By-value boxed arguments

> [!CAUTION]
> **🛑 Calling a raw vtable slot bypasses Rust's ownership and lifetime checks.**
> Move the `ComBox<I>` into the generated Rust method. A direct native caller
> must supply the same live, uniquely owned object and exact method table.
> Passing a half-null pair here is **undefined behavior**. Copying a live
> owner's `as_raw()` and passing it as a second owner can cause a double free.
> Check genuinely raw proposals at the explicit checked converter before dispatch.

A required `ComBox<I>` input moves one exclusive owner. The native argument is
the two-word `NcRawInterface` in C. The Rust vtable declares the layout-compatible
owning `ComBox<I>` parameter by value. A declared
owned result still uses a separate output pair.

NCIDL declares `fn insert(&mut self, child: ComBox<IWidget>, slot: u32) -> ComResult<(), Status>`.
The generated caller and Rust implementation both take those arguments in declaration
order and return `ComResult<(), NcStatus>`.

```rust,ignore
fn insert(&mut self, child: ComBox<IWidgetAbi>, slot: u32) -> ComResult<(), NcStatus> {
    let Some(target) = self.children.get_mut(slot as usize) else {
        return ComResult::Err(NC_E_INVALID_ARG);
    };
    *target = Some(child);
    ComResult::Ok(())
}
```

The caller prepares every argument before moving any box. At dispatch each
box becomes an owning parameter in the implementation thunk. An early error in
a copied value, a slice conversion, or a receiver guard drops every local box
still held by that thunk. A stored or forwarded box carries the sender's
exact table, including alternate tables. The table and its code must stay
live through all uses of the box and its borrows. The typed call performs no
pair-shape check, interface comparison, or vtable lookup on a moved box.
`ComBox::try_from_raw` performs those checks when converting a genuinely raw
proposal and can replace a call-lived incoming table with the implementation's vtable.

Native producers supply independent boxed owners with live, readable metadata
and code, honor the declared thread capabilities, and end borrows that depend
on a moved owner before dispatch. This includes a receiver borrow derived from
an owner being moved. Safe Rust enforces these obligations at generated calls.

Once it has the box, the implementation may drop, store, forward, or return the box through
a declared owned output. An owner stored before
an error stays stored, and an implementation-local owner drops when its scope ends.
A caller that needs continued access can keep the owner and pass a borrow or
an application handle with its own lifetime contract. The method return type determines which successful output is initialized. See [prepared output completion](contracts/COM_OUTPUT_COMPLETION.md).

`ComBox::query` returns the original owner when dynamic lookup fails.
`ComBox::query`, `ComBox::query_ref`, `ComBox::query_mut`, and
`BoxBorrow::project` reuse the validated source pair for the same exact
interface. Selection compares the IID and complete ABI signature.
`ComBox::upcast` selects a statically declared
base or `IUnknown` and transfers the same sole owner. Every boxed
allocation supplies the exact tables for all declared bases and `IUnknown`.
An owned projection uses that exact table. An inherited borrowed view can use
the physical method prefix of the original table.

## Construction access

`ComArc::new(value)` and `ComBox::new(value)` take a fully initialized Rust
value and construct the exact signed interface selected by the expected owner
type. The build checks the generated implementation's static interface tables for that
interface. Callers access owned objects through signed interfaces, and
implementations keep concrete state in ordinary Rust storage.

## Threading capabilities

The ABI signs four combinations of interface permissions. Local grants neither cross-thread transfer
nor sharing. Shared grants both. Send grants transfer, including boxed
destruction on the destination thread. Sync grants cross-thread shared access.

NCIDL declares these permissions through `builtins::Send` and `builtins::Sync`
in an interface bound list. An omitted or explicitly negated bound withholds
that permission. The two bounds determine the existing four-mode signature
encoding. The [IDL reference](contracts/IDL_MODULES.md) defines the syntax.

| Capability | Send requires | Sync requires |
| --- | --- | --- |
| `ComBox` and `ComMut` | Send evidence | Sync evidence |
| `ComRef` | Sync evidence | Sync evidence |
| `ComArc` and `ComWeak` | Both | Both |

The signed interface determines the Rust handle's thread permissions.
Generated markers implement the declared Rust `Send` and `Sync` traits.
Implementations honor those permissions for methods and applicable lifecycle
operations, including retain, release, downgrade, promotion rollback, value
destruction and final deallocation. A Local handle grants access on its
current thread. A transferable box can move to a worker, upcast to a Local
interface there, and be destroyed on that worker.

A consuming `ComBox::query` or `upcast` can select an interface whose
requirements the source already satisfies. A shared or weak query acquires
an independent reference under the same rule. Boxed `query_ref` and `query_mut`
use that rule and borrow the owner. A Shared owner can provide a borrowed Local facet
without giving up its own permissions. A Local owner cannot select a Shared
facet. Direct reborrows keep their interface, and inherited method lookup
uses the base interface. Generated input, result and callback slots use their
declared interface. A Local receiver can return a Shared borrow when its owner
or guard supplies the required access for the full lifetime of the result.

Native factories, persistence implementations and handwritten vtable adapters obey
the same signed interface contract. They keep their tables, immutable weak
lookup metadata and implementation code available for every operation the interface
grants, including release of the last weak reference.

## Contract declarations and checked values

Unit data has an intrinsic aggregate identity with the SHA-256 digest of
the exact sixteen bytes `neocogi.unit:v1\0` (hex
`6e656f636f67692e756e69743a763100`):
`88895ec8e34f7f3c989d6c940d69ec3951658e689401ce5dfa796cd06ffe0891`.
This core-owned intrinsic differs from U8 and Void. Its checked wire is one byte,
valid only as zero; its native Rust layout is zero-sized and grants no direct
wire borrowing. Arrays include this element identity even at length zero.
Unit inside a named value or an explicit method result has output storage.
A plain unit method returns void without a destination. Canonical IDL Unit tags, closed-type identity encoding and structural
Unit metadata retain their existing encodings.

IDL supports public `struct`, `enum`, `bitenum` and ordinary `interface`
declarations. Construction and observation are ordinary interface methods;
concrete classes and plugin acquisition are Rust implementation concerns.
The [IDL reference](contracts/IDL_MODULES.md) owns accepted syntax,
identity and canonical encoding. Special class/factory/event IDL roles are absent.

`ComValue` supplies a raw `AbiRepr` and a `KeepAlive` for producer-owned
temporaries. The source value and `KeepAlive` retain the regions addressed by
`AbiRepr` through the call.
Generated copied records use C field order. Copied authored payload enums
use `#[repr(C, R)]` with the declared integer `R` (default `u32`). Their checked
C record uses that tag followed by a union of C case records. Only the tag
needs initialization for a payload-free case. A stored unit remains a checked
byte. Repeatable noncopied enums retain their `i64` tag. The
[canonical enum encoding](contracts/IDL_MODULES.md#source-language)
signs this rule for declarations and open templates. An affected
aggregate can change alignment, array stride and by-value calling convention.

Checked conversion admits Boolean bytes 0 and 1. Payload enums decode an integer
tag before reading only its selected lowered payload. Records, options, arrays
and sequences use the same recursive conversion. `ComInlineValue` additionally
proves self-contained copied wire storage; native `repr(C)` alone is insufficient.

Named borrowed inputs use `NcValueRef<'_, T>`. Their native slot is a pointer to
the exact wire aggregate.
`NcValueRef::new(&value)?` retains producer storage for the call, and `to_owned()`
validates/acquires retained contents. The receiver's Rust declaration uses the
anonymous call lifetime for borrowed COM/value/buffer wrappers. Static application
data does not make temporary encoded arrays static. Retain acquired owners,
never the borrowed pointers. An active borrowed enum case carries the same two
pointer words under [directional interface slots](#directional-interface-slots).
The `ValueOption` carrier represents an optional copied value.

A matched readable copied buffer supplies valid values of its declared ABI
element type. The producer guarantees all Boolean values, tags, and active
fields, alongside live, aligned, immutable storage for the call. The receiver can borrow
storage in place when the recursive layout proof holds. This is available for
booleans, generated records and payload enums, fixed arrays and bundled
enum specializations with compatible active fields. Unit and scalar wrappers
that admit out-of-domain integers still require conversion.
Explicit raw imports and by-value arguments retain checked conversion.
[Writable outputs](#raw-output-parameter) have a separate producer obligation.
The extent must fit in a Rust slice. Length zero
permits a null element pointer and preserves the logical offset.

Matched inline arguments, results, scoped payloads and buffer elements
have no SDK byte, element or depth ceiling. `ComValue::INLINE` promises
allocation-free, checked encoding and decoding independent of local limits.
Plain copied slots additionally require `INFALLIBLE_INLINE` for valid data.
These capabilities are distinct from direct layout compatibility. A plain
readable slice requires direct borrowing on both sides. A converted readable
slice requires a bundled status result so either side can report allocation
failure. All paths retain representability, lifetime and domain obligations.

`NcValueRef::new` and `to_owned` use the inline proof when available,
including on forwarded references. Preparing or acquiring indirect values
can allocate, retain credits and use local limits. The explicit
`new_with_budget` and `to_owned_with_budget` operations share the selected
budget across the entire value. Passing a live prepared reference never
implicitly acquires its tree. Parsing, serialization and persistence keep
separate policies. See the
[recursive-value contract](contracts/RECURSIVE_VALUE_CONTRACT.md).

Built-in data interfaces exercise shared ownership and checked native calls:

```rust
use neocogi_com_sdk::{INcBytesAbi, ComBytesExt, ComStringExt, IUnknown, NcString};
let text = NcString::from_utf8_str("ABI v4");
let another = text.clone();
let bytes = text.query::<INcBytesAbi>().unwrap();
assert_eq!(bytes.to_vec().unwrap(), b"ABI v4");
assert_eq!(another.to_string().unwrap(), "ABI v4");
let identity = text.query::<IUnknown>().unwrap();
assert!(identity.as_com_ref().same_object(bytes.as_com_ref()));
drop(text); // Other strong owners still retain the immutable value.
assert_eq!(another.to_string().unwrap(), "ABI v4");
```


## Interface identity and local inspection

The native interface contract consists of an exact `NcInterfaceId` and a
typed vtable. A consumer knows the slot types from its own bindings. At
factory binding and checked discovery, compare the IID and all 32 digest
bytes. Ordinary method calls use the selected table directly. A matching
digest establishes agreement on the declared contract. The producer must
still supply valid storage, values and access for every call.

Generated `INTERFACE_CHAIN` arrays contain `NcInterfaceId` values in derived-first
order. The compiler checks their correspondence to the implementation tables.
The implicit `IUnknown` entry belongs to object table slot zero. No Rust slice
or reflection graph crosses the native boundary.

For source-level inspection, use [local Rust metadata](contracts/RECURSIVE_VALUE_CONTRACT.md#com-inspection-graph)
where generated. `IDL_INTERFACE.methods` includes inherited methods in
base-first order. Each method records its declaring IID and ordinal within
that declaration. Native clients with an interface identity alone cannot
enumerate its methods. Plugin inspection still supplies the plugin identity,
dependencies and root factory contract.

## Raw output parameter

A logical output `T` becomes four raw arguments in this order:

```c
uint64_t offset,
uint64_t capacity,
TWire *elements,
uint64_t *written
```

`TWire` is the existing generated C-layout copied wire record, not necessarily
native `T`. Boolean fields are `uint8_t`; payload enums have an explicit tag and
selected wire payload. A method's ordinary result slot, if any,
is separate. For example, a snapshot getter can return its *required total size*
while `written` is zero because supplied capacity was insufficient.

The raw caller supplies valid, aligned, exclusively writable capacity plus a
separate count slot. Regions and different output arguments must not overlap.
Zero capacity permits a null element pointer but still requires a count pointer.
Old element contents need not be initialized; the implementation must never read them.
On success delivering buffers, `written <= capacity`. The producer must initialize
the entire reported prefix with valid elements of the declared ABI type.
Every active boolean must be 0 or 1, each tag must select a valid case, and
all active fields must recursively satisfy their types. This obligation applies
to handwritten tables too. A matching signature identifies the contract.
Supplying invalid elements can cause undefined behavior in a typed caller.
Padding, inactive payloads, and the tail are never inspected.
On error no prefix is published. Raw bytes may have been modified and must be
ignored. Before any fallible preparation an entered provider zeroes each
count slot. Accumulate private counts and write them only after encoding
a complete publishable result. The caller ignores all counts on declared
Err. Pointer checks cannot prove arbitrary memory validity.

## Typed views and ordering

Implementation declarations use `NcOutputWriter<'_, T>` for self-contained
`ComInlineValue` elements. `push` and `extend_from_slice` copy valid typed
values directly when the recursive proof establishes matching layouts,
including booleans and eligible payload enums. Other elements use the codec.
Writers cannot read old values, allocate conversion vectors, or retain storage.
`forward` provides an untouched writer to another synchronous generated wrapper
using the same slots. The nested wrapper checks the count before forwarding it.
Any required layout conversion happens at the final native destination.

Callers use `NcOutput<'_, T>` from `NcOutputBuffer<T>::output(offset, capacity)`.
Acquiring the view immediately discards previous results, even if preparation
never reaches it or the view is abandoned. Retained capacity is unchanged.
Matching layouts use one reusable allocation or caller-provided
`MaybeUninit<T>` storage through `NcOutput::from_slots`. A layout requiring
conversion retains separate native and wire capacity locally. The writer,
Rust containers and allocator ownership stay local to each side of the call.

Plain Rust methods consume `PreparedOutput<'_, T>`. Call `output.prepare()?`
to check the extent and reserve storage first, including for caller slots.
Fallible methods accept `NcOutput` and prepare it internally. Forwarding
an untouched writer reuses the original reservation. Validate counts,
multiplication, alignment and single-allocation extents for each region
actually used. A writer needs only a representable wire extent.
Finish preparation before transferring owning arguments. Completion
uses reserved capacity and allocation-free inline codecs. There is no
worst-case conversion charge for unused capacity.

Thunks publish counts only after implementation success and result encoding.
Generated callers acquire the declared result, then each buffer, then publish
the complete group. Each count must fit the local index type and the requested
capacity or the call fails with `NC_E_OUT_OF_RANGE`. With a proven matching
layout, acquisition requires no element reads. Other layouts decode into
reserved native storage. A failure leaves every buffer unpublished and drops
any returned owner still local to the wrapper.

Explicit raw imports through `PreparedOutput::convert_output` check initialized
proposals for invalid contents before exposing typed elements. Implementations
validate any proposed raw owner before writing a typed result. Implementation-side
mutations and ownership transfers follow the implementation.

Readable input buffers remain `NcCopyFromBufferOffset<'_, T>`. A slice converts
to this view with logical offset zero via `.into()`. A transformation
must take explicit input and separate output. There is no generic compatibility
adapter retaining initialized input/output semantics. The obsolete wrapper and
its encoded/decoded output guards have been removed.

## Shared weak result and value transport

Generated `ComWeak<I>` results move one typed weak owner through the
writable output. Its ABI shape is one non-null common-header pointer.
The method's signed contract identifies the weak target and its threading permissions.

`NcSharedWeakRaw` also represents a borrowed header. `ComWeak::as_raw` borrows
the pointer while the weak owner keeps its reference. `ComWeak::into_raw`
transfers one weak reference. Copying either pointer leaves the count unchanged.
`ComWeak::from_raw` takes ownership of one valid transferred weak reference.
Its unsafe contract requires a non-null shared header and the declared signed
interface. For fixtures, the `test-support` feature exposes
`neocogi_com_sdk::testing::try_weak_from_raw`. This helper rejects null, a
missing interface or a stale revision. Rejection of a present token releases
its transferred weak reference through the original header. An expired token
can still hold a weak reference. Promotion returns absence once strong reaches
zero.

Borrowed aggregate fields carry typed `NcSharedBorrow` and
`NcSharedWeakBorrow` for strong and weak values. The producer establishes
each complete exact field before any typed read of the aggregate. The
borrowed strong or weak owner keeps the backing live through acquisition. Decoding
retains one independent credit per field. A partial aggregate failure
drops every acquired field. Weak fields acquire only weak bookkeeping.

IDL assigns shared weak ownership its own fingerprint tag.

## Fixed byte-copy primitives

`INcBytes::copy_to` and `INcString::copy_to` retain their exact-range
`offset, length, pointer` slots.
Both interfaces require a live receiver paired with the selected table.
Length and indexed read slots require writable scalar outputs. The SDK relies
on these preconditions directly. Both views of an SDK string address the same
UTF-8 bytes, including ranges that split a code point.

A nonempty copy requires a writable destination disjoint from the source.
An empty copy permits a null destination and still checks the offset. The SDK
also rejects a null destination for a nonempty native-sized copy with
`NC_E_POINTER`. These built-in contracts validate the whole range before
writing, so failures leave the destination unchanged.
They have never interpreted old bytes as input, need no enum conversion, and do
not represent the removed generic mutable-value path. IDL and its typed backend
output parameters always use the new four-slot protocol.

See [directional output](contracts/COM_OUTPUT_BUFFERS.md),
[output completion](contracts/COM_OUTPUT_COMPLETION.md) for examples
and regression requirements.

## Compile-time modules

A module's build script resolves its transitive source graph and emits Rust
bindings with fixed declaration signatures. Contracts have no native libraries,
module-description getters, runtime registration tables, or builtin seeding.
Cargo `links`/`DEP_*` graph metadata remains a build-time dependency protocol.

The signature covers the complete transitive module revision, preserving exact
compatibility across independently built hosts and plugins. Different revisions
may coexist while disconnected; factories and COM pointer transfers reject an
incompatible connection. Registration no longer enforces one module revision
per process.

Ordinary generated Rust bindings also expose local `IDL_TYPE`,
`IDL_INTERFACE` and `IDL_NAMES` records. A type reference in these records
carries its resolved value GUID or interface IID. The module's name table
provides canonical names and exact callable identities. The records use
Rust static references within the defining binary. Native plugin discovery reads
the plugin descriptor. Binding and interface queries compare the IID and complete
signature, and callers use the corresponding typed vtable.
[Generated IDL metadata](contracts/IDL_MODULES.md#generated-idl-metadata)

## Runtime and global registry

Native Rust loading and owned inspection reject an interior NUL before entering
the platform loader. Windows checks the original native UTF-16 path before resolving it;
Unix checks its byte path before dlopen. Both report the existing OpenLibrary
phase. The facade's UTF-8 path adapter retains its invalid-argument rejection.
Successfully opened native mappings remain process-pinned.

Before invoking the stable descriptor getter, native loading and inspection
require the selected image to export it. An ordinary import of a library that
exports the getter is insufficient and fails in `FindSymbol`. Windows PE export
forwarders and Apple Mach-O reexports are explicit exports of the selected image.
Windows also pins the image supplying the getter address. On glibc Linux, the
getter must resolve within the selected ELF link map. A local getter can call an
ordinary native dependency. Solaris and illumos restrict lookup to the selected
object with `RTLD_FIRST`. Other Unix loaders fail in `FindSymbol` when selected
exports cannot be verified. The caller's original path remains the diagnostic
spelling and, after registration succeeds, records the first selected exporting
image, including an export facade.

On Windows, owned inspection, callback inspection and required loading share one
opener. It rejects empty paths, qualifies the supplied filesystem path once with
`std::path::absolute`, and calls `LoadLibraryExW` with
`LOAD_LIBRARY_SEARCH_DLL_LOAD_DIR | LOAD_LIBRARY_SEARCH_SYSTEM32`. There is no
permissive retry or process-global search-directory change. Bare and relative
paths select files relative to Windows' native path resolution; a bare name is
not a request for PATH discovery. Ordinary imports for this open search the
selected DLL's directory and System32, subject to normal Windows module reuse
and redirection. Deploy private import dependencies beside the selected DLL.
Application, user-added, current-working and PATH directories are excluded from
this per-open search. Export forward targets resolve under the native Windows
loader policy. The original caller spelling remains the diagnostic path and
first-registration provenance; the temporary absolute path is not catalog state.

Qualification does not canonicalize links, authenticate files or bind a checked
file handle to an image. Later plugin-issued `LoadLibrary*` calls and delay
loads do not inherit these flags. Plugins and their native dependencies remain
trusted code. The low-level inspector accepts native `OsStr` paths; SDK UTF-8
adapters retain their documented encoding restriction. Missing or unsupported
native loads report `OpenLibrary` without broadening the search.

### One host, supplied access

One authority owns plugin GUIDs, dependency validation, registration order, first
provenance and pinned native code. The application links the host rlib
`neocogi_com_host`. Ordinary `#[com_main]` initializes that owner and passes a
copyable `RuntimeHandle` to application code.

Every plugin bootstrap receives access to those same immutable host tables.
A context-free callback in a table executes in the host and reaches its private
singleton in the linked host. A nested acquisition from plugin A to B
forwards that canonical host bundle again. Handles own no registry and select no
implementation; reusable libraries take a handle from their caller. There is no
global/default facade, per-plugin cache or fallback host discovery.

The supported application has one ordinary startup. Additional independent
initialization requires an explicit path outside that composition; mere linkage
does not initialize state. No owner counter or Cargo/linker singleton detector
is part of the contract. Separate processes/Wasm instances have separate owners.

Plugin operations use one table; diagnostics and persistence keep independent
tables because their callback and caller-owned context lifecycles differ.

## Plugin descriptor and registered information

`NcPluginDescriptor` is the plugin-authored input. It carries the plugin
identity and release version, hard dependency records, the exact signed root
interface, and its bootstrap function. `#[plugin]` derives the root
contract from the typed Rust acquisition return and creates this immutable descriptor.
A generated root is a closed ordinary interface backed by shared storage. Its
own and inherited methods all take shared receivers. It may expose a finished
service or typed construction methods, including methods that return boxed
products with exclusive access. Existing wire field names such as
`root_factory` describe the root.
The accessor and native export return metadata without registration or acquisition.

| Plugin boundary | Current contract |
| --- | --- |
| Metadata input | `NcPluginDescriptor`; no separate plugin-kind qualifier. |
| Generated Rust accessor | `plugin_descriptor()` borrows assembly metadata. |
| Native getter | `NcGetPluginDescriptor`, exported as `nc_get_plugin_descriptor` by `#[plugin]` under `dynamic-plugin`. |
| Validation | `validate_plugin_descriptor` checks metadata without acquiring a factory or checking whether plugins are registered. |
| Static registration | `RuntimeHandle::register_plugin_descriptor` validates and publishes the descriptor after requiring registered plugin dependencies. It returns a `RegisteredPlugin`. |
| Unregistered library inspection | `RuntimeHandle::with_plugin_library_descriptor` provides the validated descriptor to a synchronous callback. |
| Registered inspection output | `NcPluginInfo` / owned `PluginInfo`, including first registration origin. |
| Factory binding and acquisition | `bind_root::<T>()` checks the exact contract. Each `BoundRoot<T>::acquire()` transfers an independent owner on success. |

The stable getter takes a pointer to one descriptor-pointer output slot and
returns `NcStatus`. The descriptor starts with C fields `uint32_t abi_magic`
and `uint32_t abi_version` at byte offsets 0 and 4. The consumer reads the
version only after the first word matches `NC_COM_ABI_MAGIC` (`0x4e434241`).
The version must equal `NC_COM_ABI_VERSION` before the consumer reads the
complete immutable descriptor. Static registration checks the same header.
The getter name, signature, marker value, and header field offsets stay fixed
from ABI v4 onward. An unrecognized marker is rejected before the reader uses
the version field. An unsupported ABI version is rejected before the reader
uses the descriptor body.

After accepting the header, validation checks both text byte counts before
reading either string. A qualified name longer than 1,024 bytes or a plugin
release label longer than 128 bytes returns `NC_E_INVALID_ARG`. Validation then
checks the admitted text against the existing ASCII name and release rules.

The plugin owns the descriptor's storage and code. Static registration requires
the entire graph to remain immutable for the process lifetime, including referenced
text, dependency tables and signature bytes. A static root reference alone does
not prove these raw-pointer lifetimes. Dynamic registration pins the exporting
library. Descriptor copies own neither those allocations nor a library mapping.
The generated getter returns `NC_E_POINTER` for a null output. For a writable
slot it writes the immutable descriptor directly. Const checks cover the signed
root, dependency count and dependency GUIDs. A descriptor may declare up to
`NC_COM_MAX_PLUGIN_DEPENDENCIES` hard dependencies in declared order. Validation rejects a greater count
with `NC_E_OUT_OF_RANGE` before borrowing or scanning the dependency array.
This rule applies to static registration, dynamic loading and descriptor
inspection. Dependencies must have distinct, non-nil plugin GUIDs and must
exclude the declaring plugin's own GUID. The receiving loader validates the
actual descriptor and its origin before registering the image. The
[host registration limit](#publication-provenance-and-repeated-loading)
applies independently.

`NcPluginInfo` is a borrowed view projected from a registered catalog record.
It includes the registration index and first origin. The SDK's owned `PluginInfo`
copies text, paths and dependency GUIDs for inspection. `RegisteredPlugin`
retains the issuing plugin table, registration index, GUID and exact root
identity. Copying either Rust value acquires no COM reference. The linked
batch loader issues handles directly from its committed records in input order.
Each record must come unchanged from the same host that issues the handle.
An ordinal alone cannot identify its issuing host.

## One authoritative record

The catalog has one append-only record per registered plugin GUID and one
GUID-to-record index. A record retains one validated process-lived descriptor and
its first registration origin: static storage or an owned dynamic library path.
The descriptor supplies the ID, dependency table, name, release version and exact
single factory contract. No independent ID field or dependency projection Vec is
stored beside it. The actual origin is supplied before validation/publication;
dynamic loading never constructs a provisional static registration.

Registration, lookup and enumeration use the same allocation-free projection of these records.
There are no parallel ID vectors, cached metadata summaries or module-to-plugin
joins. Enumeration returns complete records, removing the need for repeated
lookups to assemble plugin, factory and dependency information. Registration and inspection share this one authoritative record.

| `NcPluginInfo` field | Meaning and owner |
| --- | --- |
| `plugin_id` | Stable GUID derived from the qualified plugin name. Used for discovery and dependency identity. |
| `qualified_name` | Borrowed immutable descriptor text; copied to `PluginInfo.qualified_name`. |
| `version` | Plugin release text, distinct from interface ABI signatures. |
| `library_path` | First successful dynamic caller path; empty denotes static origin. Provenance, without reopening a file. |
| `factory.interface` | Exact root factory IID and full ABI signature retained in static or pinned storage. |
| `dependencies` / `dependency_count` | Original immutable aligned `NcPluginDependencyDescriptor` array in declared order, borrowed directly from the validated descriptor. At most `NC_COM_MAX_PLUGIN_DEPENDENCIES` entries. |
| `registration` | Issuing table's `size_t` index into the append-only catalog, including index zero. Used for acquisition. |

`NcFactoryInfo` contains the exact signed interface identity. That identity
includes the interface's threading minimum. Reading metadata never invokes
the factory bootstrap.

All views returned by registered-plugin lookup and enumeration remain readable
for the process lifetime. Descriptor and dependency storage is static or pinned;
path buffers are immutable heap allocations. Catalog vector growth moves the
records, not that backing storage. The projection never points into a
movable record, stack temporary or temporary metadata copy. The caller may read
views after the catalog read guard is released.

The facade copies text, paths and GUID arrays into owned `PluginInfo` values.
Changing those values cannot change registration state. `FactoryInfo.interface`
retains the existing process-lived signature view rather than copying a contract
or acquiring a native handle. The raw ABI trusts valid aligned/readable pointer
storage; scalar shape checks are not arbitrary-pointer validation.

## Unified C table

The implementation exposes `neocogi_com_host::initialize_runtime()` as its safe
Rust entry, returning a validated `RuntimeHandle` from its existing singleton without
plugin calls. It owns unsafe adoption of the complete static graph; safe
startup never promotes a raw record returned by an arbitrary module. The separate
`initialize_process()` provides the immutable C description for ABI bootstrap:
`NcHostApi` starts with the byte size (`size_t`), followed by the fixed
`abi_magic` and native `abi_version` (`uint32_t` each). The following three
pointers select the runtime, debug and persistence tables. The complete graph and callback code
remain process/instance-lived, including after main returns. Copying the
description copies access to the same registry.

`validate_host_api` checks the exact host size, then the marker, then the
current ABI version before reading child pointers. The three child sizes must
match their respective table layouts. Each child belongs to the same immutable host graph
and carries its byte size as its first field. An unrecognized marker, unsupported
version, or wrong size returns `NC_E_ABI_VERSION`. A required null pointer returns
`NC_E_POINTER`. The checks invoke no callbacks and retain nothing. The unsafe
caller guarantees readable backing and callable code. Adoption additionally
requires those guarantees for the entire process lifetime.

The three tables are `NcPluginApi` for plugin operations, `NcDebugApi` for
diagnostics, and `NcPersistenceApi` for caller-owned persistence contexts. The
safe handle stores private references after checking the host API. Handle copies can cross
threads. Host callbacks must support concurrent calls, and caller-owned
persistence contexts keep their thread-local and exclusive-borrow restrictions.

| Runtime operation | Result and purpose |
| --- | --- |
| `register_plugin_descriptor` | Validate and atomically register a static descriptor. Write its complete registered view on success. |
| `load_plugin_library_utf8` | Load a single mandatory trusted plugin library through the same host publication boundary as a batch. Write its complete registered view on success. |
| `bind_factory_plugin` | Check the issuing registration and expected IID/digest. On success write an `NcBoundFactory` with a stable context and acquisition function. |
| `plugin_info` | Write one complete borrowed record, or return `NC_E_NOT_FOUND`. |
| `plugin_count` | Snapshot number of all registered plugins, including static ones. |
| `plugin_infos` | Fill complete records in successful registration order under one read guard. |
| `inspect_plugin_library_utf8` | Open and validate an unregistered library, providing its descriptor to a synchronous callback. |

An unknown GUID is distinguishable from a registered plugin with no dependencies:
lookup returns `NC_E_NOT_FOUND` for the former and a complete zero-dependency
record for the latter. Lookup checks a null output first (`NC_E_POINTER`) and
writes nothing on failure.

## Enumeration protocol

The raw count is a snapshot, not a reservation. Registration can grow the catalog
between count and fill. Each fill acquires one read guard, fixes the ordered set
of records, projects every field and releases the guard before returning.

1. `out_len` must point to writable, aligned storage for one `usize`. Null returns
   `NC_E_POINTER` without writing any record.
2. Write the current required length to `out_len`.
3. If capacity is insufficient, return `NC_E_INSUFFICIENT_BUFFER`. No record is
   written, including when `out` is null. The caller may allocate and retry.
4. If the required length is zero, return `NC_OK`; null `out` is accepted.
5. Otherwise `out` must provide aligned writable storage for the advertised
   capacity. Null returns `NC_E_POINTER`. Data and length outputs must not overlap.
6. Write exactly the required prefix and return `NC_OK`. Spare slots are untouched.

A successful fill is one coherent metadata snapshot; later registration does not
change it. It does not snapshot live factory objects or their reference counts.
The Rust `plugins()` wrapper sizes its fallible reservation from the count,
up to `NC_COM_RUNTIME_MAX_REGISTERED_PLUGINS`. A short fill reports the next
required capacity. The wrapper makes at most eight strictly growing retries
after the initial fill. Dependency copies apply the descriptor
bound `NC_COM_MAX_PLUGIN_DEPENDENCIES`. Individual text copies allow at most 1 MiB. Invalid raw
scalar/count shapes return statuses before allocation or dereferencing those
arrays. The enumeration and text-copy bounds govern the facade's storage.

## Rust application API

Registered metadata is available directly on `RuntimeHandle`; no intermediate
`Inspection` or `PluginRegistry` context is needed:

The executable explicitly selects the host implementation in Cargo and uses:

```rust
#[neocogi_com_sdk::com_main]
fn main(runtime: neocogi_com_sdk::RuntimeHandle) {
    for plugin in runtime.plugins().unwrap() {
        println!("{} {}", plugin.qualified_name, plugin.version);
    }
}
```

Its manifest enables `neocogi-com-sdk`'s `runtime` API wrappers and directly depends on
`neocogi-com-host`. The handle itself is available without `std` or `runtime`;
only richer API wrappers require that feature. `com_main` supports safe synchronous
nongeneric `fn main(runtime: RuntimeHandle)`, preserving normal `()`/`ExitCode`/`Result`
returns, `?`, cfg and lint scopes. Explicit `neocogi_com = path, neocogi_com_host = path`
arguments support renamed dependencies. It adds no executor.
The selected path must expose `initialize_runtime() -> RuntimeHandle`; safe forwarding
modules can return a previously validated handle. A raw record is a compile-time type
error. An inconsistent canonical graph is an internal host error at initialization.

The [factory walkthrough](COM.md) executes generated typed registration,
acquisition and ordinary construction. Tests may initialize their explicitly
selected host with the safe `neocogi_com_host::initialize_runtime()`;
ordinary reusable libraries accept the resulting handle rather than initialize.

`find_plugin` returns `Option<RegisteredPlugin>` from an allocation-free GUID
lookup. With writable output storage, the native lookup callback returns `NC_OK`
with a complete view or `NC_E_NOT_FOUND`. The Rust facade treats any other status
in this path as a supplied-host contract violation. `plugin_info` copies metadata
and can report copy or allocation errors. `plugins` returns owned
complete records in registration order; callers no longer enumerate IDs and then
perform three extra metadata queries per plugin. Applications can use the factory
contract to explain what the plugin supplies without creating a factory object.
`RuntimeHandle::load_plugin_library(path)` uses the issuing host's single-library
operation. The application can call the linked Rust function
`neocogi_com_host::load_plugin_libraries(paths)` to load a batch. It returns one
`RegisteredPlugin` per input, in input order. The catalog enumerates new entries
in dependency order.

The generated factory example in the COM/IDL documentation tests exercises actual
typed acquisition; catalog tests exercise these direct methods against C tables.

A generic host can call `registered.acquire_root_erased()` to obtain a
thread-local `ComArc<IUnknown>`. See [acquisition and ownership](#acquisition-and-ownership)
for how the caller moves the root to the implementation's `IUnknown` vtable.

## Acquisition and ownership

Acquisition means obtaining one owned root factory COM reference. The descriptor
stores `acquire: Option<NcAcquirePluginFactory>`; generated bootstrap code adapts
the implementation's typed construction policy to that fixed supplied-host ABI.
The raw bootstrap is `unsafe extern "C" fn(*const NcHostApi) -> NcFactoryResult`.
The host binds a registration and expected `NcInterfaceId` once. The returned
C record holds a process-lived opaque context and an
`unsafe extern "C" fn(*const c_void) -> NcFactoryResult`. Its issuer pins the
registration, host graph and callbacks through all acquisitions. The authored
`#[plugin]` function receives that issuer's `RuntimeHandle` and returns
`Result<ComArc<RootAbi>, NcStatus>`. `RuntimeHandle::try_from_host_api` validates
an independently supplied raw graph. A generated bootstrap uses the validated graph.

```c
typedef union {
    NcRawSharedOwner owner;
    uint8_t inactive[sizeof(NcRawSharedOwner)];
} NcFactoryPayload;

typedef struct {
    NcStatus status;
    NcFactoryPayload payload;
} NcFactoryResult;
```

Negative status selects the initialized inactive byte arm and transfers no
reference. A nonnegative status selects the owner arm and transfers one
`NcRawSharedOwner`. Generated success uses `NC_OK`. Native code initializes
the selected arm and supplies a common shared header for any complete
transferred owner record. Consumers branch on `status` before reading the
owner arm.

A plugin may create a fresh factory or retain an existing instance. The runtime
promises no singleton and no identity reuse between successful calls.

A registration belongs to its issuing table. Separate hosts can issue the
same numeric ordinal. `RegisteredPlugin::bind_root::<T>()` checks the index,
IID and exact signature while the registry is borrowed. Binding can fail
before any implementation code runs. Registry growth leaves the binding usable.
`BoundRoot<T>::acquire()` invokes the bound function without a registry lock
or further identity lookup. Bootstrap can reenter the host and run concurrently.
Each success transfers an independent strong reference. The stock host returns
the plugin's result unchanged, including a positive status such as +1. On
error only the status is inspected. The caller reads the owner only on success.

Typed acquisition preserves the incoming exact table. Erased acquisition
moves the same strong credit to the allocating module’s `IUnknown` vtable at
`type_info.interfaces[0]`. An explicit checked importer still rejects
missing words, wrong IID or stale signature before publishing a typed success
and releases a genuine complete rejected transfer. Product construction occurs
through factory methods.

Loading and metadata queries never acquire factories. Registration does not need
an application factory type and does not traverse the IDL contract graph. Exact
compatibility belongs to factory acquisition and subsequent interface transfers.

## Publication, provenance and repeated loading

Native open, symbol lookup, descriptor entry and validation run outside the catalog
lock. The live loader opens supplied paths in input order and retains the first
selected image's descriptor, caller path and optional persistence constructor export
through publication. Initializers and descriptor entrypoints can use existing host
registrations. They must work before any new batch record is published and must
avoid nested plugin loads. Factory acquisition can use the completed batch.
The platform resolves ordinary native imports under its own loading policy.

The linked Rust batch function validates every path before opening a library.
Each path must have a nonempty UTF-8 spelling without NUL bytes. An empty
input returns an empty vector.

The host validates the live batch against one catalog write guard. Every hard
dependency must already be registered or belong to the batch. The host rejects
missing dependencies with `NC_E_NOT_FOUND`, conflicts and cycles with
`NC_E_INVALID_ARG`, and exhausted capacity with `NC_E_OUT_OF_RANGE`. It reserves
catalog storage, then publishes all new records under that guard in dependency
order. Among ready plugins the first input position wins. A failed batch adds no
catalog records. Opened mappings remain pinned and native code may already have
executed. Plugin code and user callbacks run outside the catalog guard. A static
registration still requires all of its dependencies to be registered first.

The same GUID and descriptor address reuse the first registration and consume no
extra capacity. A different descriptor claiming that GUID returns
`NC_E_INVALID_ARG`; matching name or version text alone does not make plugins
interchangeable. Repeated static registration is idempotent. A later dynamic open
of the same already-static descriptor preserves its original static origin.

Native mappings remain pinned until process exit, including inspection-only opens
and failures after opening. Pinning belongs to the platform loader's never-unload
policy; dropping the symbol-resolution wrapper does not close a mapping. Catalog
provenance holds no optional native handle or handle-free test substitute.
Repeated loads still open and validate the library;
catalog idempotency does not suppress native loader calls or initialization.
Once registered, metadata and factory acquisition do not reopen the origin path,
so the plugin remains callable after its file is removed.

Core sets **`NC_COM_MAX_PLUGINS` to 1,024**. The descriptor, catalog and
inspection planner derive their limits from this constant. Each counts
different items.

The host accepts at most `NC_COM_RUNTIME_MAX_REGISTERED_PLUGINS` distinct
plugins in total, including both static and dynamic registrations. Each
published catalog record uses one slot. Repeating an admitted descriptor
reuses that slot even at capacity.
Inspection-only opens create no record. Repeated inputs write one result per path.
Only new plugin identities consume additional slots.
A new identity with satisfied dependencies fails at capacity with `NC_E_OUT_OF_RANGE`
under the operation's normal failure policy. A descriptor with
1,024 dependencies can pass metadata validation, but registering that plugin
would require 1,025 slots including its dependencies.

The Rust dependency planner accepts at most
`NC_COM_MAX_PLUGIN_PLAN_ARTIFACTS` input artifacts per plan.
`neocogi-inspect plan` checks the path count before opening any libraries.
Its diagnostic dependency order covers only the selected artifacts.
The live host checks its current catalog and remaining capacity.
There is no unloading, path discovery, recursive dependency loading or an
independently initialized runtime.

`plan_plugin_load_order` accepts caller-built plugin descriptions. It uses
each distinct dependency plugin GUID once per input plugin. For example, a
plugin whose dependency list is `[A, A, C]` has the prerequisites `A` and `C`.
Every distinct prerequisite must appear among the selected artifacts. The
planner limit applies to the input plugins. Native descriptor
admission applies its own [declared-row validation](#plugin-descriptor-and-registered-information).

## Unregistered inspection and errors

`RuntimeHandle::with_plugin_library_descriptor(path, callback)` remains unsafe: the
path selects trusted native code, and opening can execute platform loader code.
It validates a descriptor and invokes the callback synchronously exactly once,
without registering the plugin, acquiring a factory or following dependencies.
The host must pass the validated descriptor by reference and return the caller's opaque
context unchanged. The general C callback accepts a caller-selected null
context. The private Rust adapter supplies a live stack address and relies
on receiving that same address and a valid descriptor, including with custom
hosts. The descriptor graph is borrowed only during the callback. Copy any
metadata needed afterward.
Do not retain descriptor pointers or panic across the C callback boundary. Once
opened, the mapping is pinned even if validation or the callback later fails.

`neocogi-inspect diff --compat` compares the saved contract metadata, including
the numeric ABI version. During WIP, live interoperability requires builds from
the same revision even when saved snapshots agree.

| Operation | Failure policy |
| --- | --- |
| Static registration | Ordinary validation/dependency/identity status; no partial publication. |
| Required live loading | Native loading, description, dependency, cycle, identity or capacity failures diagnose and abort. |
| Raw single-load arguments | Invalid null pointers, a misaligned output, an unrepresentable path length or an invalid path return statuses before opening the library. The SDK treats these statuses as fatal. Successful load and registration write complete views. |
| Factory binding | An invalid registration index or incompatible IID/signature fails before bootstrap. GUID lookup reports catalog absence. |
| Bound factory acquisition | Each invocation returns its bootstrap status, including a plugin's `NC_E_NOT_FOUND`. |
| Registered metadata | `None` for missing Rust lookup; raw `NC_E_NOT_FOUND`; copy/allocation errors remain statuses. |
| Unregistered inspection | Recoverable loader/validation/callback status. Callback status is returned unchanged by C; Rust callback errors are normalized. |

A required native loading failure delivers its typed plugin error event
synchronously before attempting the console diagnostic. Console writes are best
effort and the process explicitly aborts even if stderr refuses output. The SDK
applies the same console and abort policy to local path conversion and failed
raw argument statuses. The linked Rust batch reports invalid paths at that same
preflight boundary. The host takes its stderr lock after the debug callback.

## Verification boundaries

The regression suites check complete lookup/enumeration agreement, dependency
ordering, failed publication, duplicate registration, owned copies, borrowed
views across catalog growth, null/empty/undersized buffers and untouched spare
slots. They also verify that metadata does not invoke bootstrap, that loading
checks the native ABI before borrowing layouts, and that independent
C layouts match the combined table and plugin record. The C caller exercises
inspection against a real library through the linked host, checks the callback
context and failure status, and verifies registration order and untouched
storage on short and spare-capacity fills.
Native-library tests cover getter provenance across native imports, identity
conflicts, post-unlink metadata and retained factory code. Both independently
loaded and statically linked plugins exercise the same contracts. Generated
factories still undergo exact identity checks.

## Serialization format objects

Value serialization uses the COM-owned [format interfaces](contracts/SERIALIZATION_FORMATS.md).
A shared `ISerializationFormat` factory returns exclusive serializer and source
objects. Typed local values use borrowed `Serializer`/`Deserializer` facades;
primitive values, names and counted container operations cross their C vtables.
Input is copied before an owning source returns, and committed output is copied
into fresh caller storage. Fixed-buffer NCB conveniences use scoped,
nonretainable objects. `ScopedSerializer::borrow_mut` and
`ScopedDeserializer::borrow_mut` borrow those objects for exclusive method access.
Format/schema failures make a session terminal, and finish
requires exactly one complete document. ABI rejections do not enter the implementation.

The selected format's writer and reader define record field order and lookup.
The persistence host forwards these operations. JSON records use member names,
and NCB records use field positions. See
[record field order](contracts/SERIALIZATION_FORMATS.md#record-field-order).

A write declares the aggregate count or payload arity once. After
its last child completes successfully, the codec completes the aggregate and
supplies it as a child of its parent. Typed readers keep one value scope so
they can finish schema-driven field selection after consuming the last
encoded field. Leaving that scope checks complete consumption. Document
`finish()` remains explicit in both directions. All clients, including the
graph persistence host, write counted sequences in final element order.
See the [format session contract](contracts/SERIALIZATION_FORMATS.md#session-and-container-states).

NCB remains format version 1 and preserves existing bytes. Names are available
for other formats without adding names to NCB. This supersedes the concrete
NCB-cursor restriction from 0.1.0 and changes the Rust value-trait API. Discovery
family 2 is used by the 0.3.0 release.

The reusable serialization rlib owns unconditional/default NCB and an optional custom JSON
codec. A separate thin dylib shim exports its static plugin descriptor.
Failed owning sessions expose `ISerializationDiagnostics`; convenience operations
copy the first failure message, logical path and available source coordinates
into a caller-owned error before releasing the session.

The object-stream contracts `IObjectWriter` and `IObjectReader` inherit the
scalar and container slots of these format interfaces. A scoped object
adapter uses a single exclusive call gate for both the inherited prefix and
its own object methods. The prefix advertises the derived interface identity
while dispatching to the same scoped storage. Each nested object callback
needs its own reborrowed scope. An object reader applies the document's requested
bounds before returning any value count or string length to a provider. A
provider's typed field and ownership errors are reported to the same scope.
Receiver-free construction writes its raw owner slot only on success.

## Persistence and diagnostics

`NcPersistenceApi` allocates and destroys a thread-local context for class
constructors. Registration takes exclusive access and operations borrow the
context. The application selects a live shared format for each operation.
The host owns every copy of its registry and its traversal storage.
`IPersistable` has one native method, a shared call to `write` with a mutable
`IObjectWriter` borrow. The class has a separate receiver-free reader.
Both use call-scoped interfaces. NCIDL supplies the interfaces. In Rust,
`#[com_object]` generates the concrete class's facet and field operations.
A class declared with `persist = false` uses the ordinary class GUID, null
schema and zero schema length. Its interface catalog excludes `IPersistable`.
Use this for live resources such as codec sessions and notification channels.
A persisted unit struct still has an empty record schema and exposes
`IPersistable`. The field count never determines whether a class is persistent.

The Rust SDK generates the class schema and both `Persisted` methods
from one declaration. Each saved field is written and read once per record
using the same name and type. Both operations omit skipped fields. The
reader initializes those fields with `Default`. The optional
`after_deserialize` hook runs on the private Rust value before allocation.
Each Rust `Persisted::write` implementation must supply one complete value.
The native writer checks the counts in the stream. Individual Rust calls
are invisible to it.
An ordinary Rust record or enum can use `#[derive(Persisted)]` to supply
the same operations for inline use. Only a COM owner needs a class entry.
Applications explicitly register constructors. The native interface still
has one method and the reader remains a separate function. See the
[graph document and provider contract](../crates/host/PERSISTENCE.md).

### Class constructor admission

The host validates the reachable definitions in each canonical schema.
A cycle of inline fields would require infinite storage. Reject it with
`NC_E_INVALID_ARG` even if the cycle occurs inside an unused variant.
A sequence stores its elements indirectly and breaks an inline cycle.
Every reachable definition must still be present exactly once.

The ABI v4 persistence table also includes `register_arc`, `register_box`
and `import_static`. The first two slots take an exclusive context pointer
and a pointer to one immutable row of the corresponding kind. Both use
the same validation rules as table import. Success from `NcReadArc` initializes one
shared-owner output. Success from `NcReadBox` initializes one boxed-owner
output. Both callbacks receive the exact mutable `IObjectReader` pair. The
native class table describes the owner the callback will construct.

A loaded plugin can additionally publish
`nc_get_persistence_constructors`. An application imports its entries by
calling `register_plugin` with an exclusive persistence context, the issuing
`const NcPluginApi *` and its `NcPluginRegistration` ordinal. The issuer
must match the runtime owning that context. The host resolves the optional
export in the first admitted plugin's pinned native namespace using the
same origin and forwarding rules as the required descriptor getter. The
path is never reopened for import. A static registration or a native loader
report of no callable export returns `NC_E_NOT_FOUND`. This includes an
unresolved forward target when the platform returns its ordinary missing-symbol
status. An origin, pinning or issuer error returns `NC_E_INVALID_ARG`.

The constructor getter takes `const NcPersistenceConstructors **out`.
It runs during explicit import, after the host releases the catalog guard.
On success it writes a pointer to an immutable native table. Its
`plugin_id` must equal the admitted descriptor's ID. Admission validates
the entire batch before publishing any entry to the caller's context.

```c
typedef NcStatus (*NcReadArc)(NcRawInterface reader, NcRawSharedOwner *out);
typedef NcStatus (*NcReadBox)(NcRawInterface reader, NcRawInterface *out);

typedef struct {
    const NcObjectTypeInfo *type_info;
    NcGuid saved_alias;
    const uint8_t *input_schema;
    size_t input_schema_len;
    NcReadArc read;
} NcArcReadEntry;

typedef struct {
    const NcObjectTypeInfo *type_info;
    NcGuid saved_alias;
    const uint8_t *input_schema;
    size_t input_schema_len;
    NcReadBox read;
} NcBoxReadEntry;

typedef struct {
    size_t size;
    NcGuid plugin_id;
    const NcArcReadEntry *arcs;
    size_t arc_count;
    const NcBoxReadEntry *boxes;
    size_t box_count;
} NcPersistenceConstructors;

typedef NcStatus (*NcRegisterArc)(NcPersistenceContext *, const NcArcReadEntry *);
typedef NcStatus (*NcRegisterBox)(NcPersistenceContext *, const NcBoxReadEntry *);
```

The linked import slot receives the exclusive context and a readable sized
provider table. The table and row arrays stay readable through the call. The
type info, class tables, schema bytes and callable code stay usable throughout
their registered lifetimes. A null row array is allowed for zero rows. A nil
alias registers the class's current saved GUID. A different alias is load-only.
The input schema describes the record to decode. The current class table
describes the owner returned by the reader. The two may differ for a
historical input. The following combinations are allowed.

| `saved_alias` | `input_schema` and `input_schema_len` | Meaning |
| --- | --- | --- |
| Nil | Null and zero | Current class, using its canonical schema. |
| Distinct nonnil GUID | Null and zero | Load-only alias with the current field shape. |
| Distinct nonnil GUID | Nonnull and nonzero | Load-only migration. Validate the canonical historical bytes against the alias GUID. |

An alias equal to the current GUID, a nonnull empty schema or a current
row with separate input bytes returns `NC_E_INVALID_ARG`. Historical bytes
must remain immutable and readable for the lifetime of registration.
A migration preserves owning relationships, weak assignments, required
signed interfaces and admitted destruction bounds. Row pointers themselves
are borrowed only for the call.

Admission checks every row before publishing any entry. Missing required
pointers return `NC_E_POINTER`. Unreadable declared extents are outside the
producer contract, and size or signed-contract mismatches return
`NC_E_ABI_VERSION`. Duplicate keys or interface IIDs return
`NC_E_INVALID_ARG`. A representable shape that exceeds the resource limit
returns `NC_E_OUT_OF_RANGE`. Allocation refusal returns `NC_E_OUT_OF_MEMORY`.

Each registered reader agrees to supply the current class GUID and the exact
set of signed interfaces in its admitted class table. Save checks the same
catalog against the current reader once per distinct shared allocation.
The retained owner keeps that immutable catalog live through emission.
A class GUID alone cannot establish agreement for another allocation.
Each inline box presented by a writer is checked on both passes.
Restore checks the returned owner after checked raw adoption and before
admitting it to the private graph. A load alias checks the reader's current
class. Equivalent catalogs can
use different table addresses and orders. An unexpected current class GUID
returns `NC_E_INVALID_ARG`. The host checks required IID and digest pairs in
registered order and returns `NC_E_NOINTERFACE` for a missing IID or
`NC_E_ABI_VERSION` for a different digest. Extra interfaces after all required
matches return `NC_E_INVALID_ARG`. A rejected genuine transfer releases the
original owner under the callback's declared ownership contract. An earlier
failure recorded by the scoped reader keeps its status.

### Graph save and restore

`save_arc` and `save_box` take a shared borrow of the constructor context,
the exact shared or boxed root borrow, the caller-selected format and the
caller's graph limits. The context remains shared-borrowed through all
synchronous graph callbacks. Registration and destruction require exclusive
access.

The declared class schema includes all transitive dependencies of its saved
fields, even when an optional field is absent. An interface field declares
its exact signed interface contract. For a live object reached through an
owning interface field, the host reads the concrete class GUID from the
allocation's type information and extended `IUnknown` vtable. The document's
leading type table lists the distinct concrete classes of its saved shared
definitions and inline boxes, including the root. An unused registered
implementation of an interface has no effect on the table, saved bytes, type
count limit or required readers. A weak reference creates no definition or
class entry.

The host retains one original `IUnknown` credit per shared definition for the
duration of save. In discovery, it records Arc occurrences from a shared
definition or boxed root and its inline box writers. The host invokes the
recorded shared providers after the enclosing writer returns. An inline box
provider runs synchronously within its owner borrow. A scoped writer reports
its first failure. A provider's failure can end save before the host invokes
the shared providers queued during that call.

The host checks a shared definition's wire and callback scopes independently
of the scopes in which its reference was written. Owning and release paths
still include the inline boxes and aggregates at each reference. A weak target
must have a strong definition in the document. Object IDs identify allocations
within one document. The caller supplies a stable view throughout save,
including across reentry.

Every successful graph save invokes each shared definition's writer twice
and each inline box writer twice, including a boxed root. During traversal
the host collects concrete class GUIDs and orders shared definitions before
opening a serializer. During serialization it writes the sorted class table,
shared definitions in child-first order and the root. The host supplies
final sequence lengths and class indices to every format.

The caller and all writers keep every saved field unchanged throughout both
passes. Providers write exactly their declared fields in an order the format
supports and repeat that order in both passes. They use the declared variant
encoding and report references exclusively through
`write_arc`, `write_weak` and `write_box`. The host checks the ordered
sequence of Arc targets and paths, weak targets and inline class GUIDs.
A missing, added or different occurrence returns `NC_E_INVALID_ARG` unless
an earlier operation already failed. The set of discovered classes must
equal both the emitted class set and the file table. These checks do not
detect every change to scalars or same-class boxes. The format controls
physical field ordering and encoding.

After successful codec finish and byte length admission, native save initializes
its writable result slot with the exact boxed `ISerializationOutput` pair.
The caller owns that result independently of the save borrows and releases it
through the codec's allocation operations. Failure leaves the slot untouched.
A later copy or file write reports its own status. The Rust convenience API
copies the completed bytes once into a caller-owned vector.

`restore_arc` and `restore_box` take a shared context borrow, the exact
shared borrow of the caller's selected `ISerializationFormat`, an optional
exact Local `IUnknown` construction capability and the input byte slice.
Both native borrow slots are two pointer words. Both words in the optional
context slot are null for absence. A complete present pair retains its caller
credit through the call. The result slot is writable for the corresponding
raw owner and stays untouched on failure.

All four save and restore slots take the following record **by value**.
The final word bounds total UTF-8 payload bytes independently of encoded
size. Its default in Rust is 16 MiB. Each save pass and the validation
pass apply that bound separately. A single string must also fit `bytes`.
Field and variant names are metadata and do not count as string payloads.

```c
typedef struct {
    size_t bytes, elements, value_depth, values;
    size_t objects, object_depth, types, references, pending_weaks;
    size_t decoded_text_bytes;
} NcPersistenceLimits;

typedef NcStatus (*NcSaveArc)(const NcPersistenceContext *, NcRawSharedBorrow format,
    NcRawSharedBorrow root, NcPersistenceLimits, NcRawInterface *out);
typedef NcStatus (*NcSaveBox)(const NcPersistenceContext *, NcRawSharedBorrow format,
    NcRawBoxedBorrow root, NcPersistenceLimits, NcRawInterface *out);
typedef NcStatus (*NcRestoreArc)(const NcPersistenceContext *, NcRawSharedBorrow format,
    NcRawSharedBorrow context, const uint8_t *input, size_t len,
    NcPersistenceLimits, NcRawSharedOwner *out);
typedef NcStatus (*NcRestoreBox)(const NcPersistenceContext *, NcRawSharedBorrow format,
    NcRawSharedBorrow context, const uint8_t *input, size_t len,
    NcPersistenceLimits, NcRawInterface *out);
```

**Validate.** The host opens one source and reads exactly the class table,
shared definitions and root. It resolves every file row and its input
schema. It checks field shapes, signed reference requirements, ownership,
reachability, resource limits and exact class membership. Every file row
must be used by a shared definition or inline box including the root.
Additional registered readers are allowed. Strong references must select
earlier definitions and a shared root selects the final definition. Weak
references can target any strongly reachable definition. All input scopes
and codec `finish()` must succeed before the first application constructor.
The host releases the codec before construction.

**Rebuild.** The host supplies the validated record to each registered
reader in file order. A scoped reader consumes the exact input schema in
declaration order, regardless of the physical order supported by the
format. It constructs a box at its field and returns a credit on an earlier
owner for each Arc. A provider must consume the entire record exactly once,
use the declared types, preserve all owning references and keep the graph
private. The host checks each returned owner against the current signed
class and binds deferred weak fields after all owners are complete. Failure
drops the private graph and leaves the output untouched. A valid document
can still fail application checks, allocation, owner admission or weak
assignment. The host cannot roll back application side effects.

### Diagnostic messengers

`NcDebugApi` separately owns callback messenger creation/destruction. At most
64 messengers are live. The host retains matching records in a fixed-size local
array in registration order, releases the registry lock, and then invokes the
callbacks. Snapshot storage requires no heap allocation. Final destruction
prevents new entry and waits for active callbacks to finish.
Callbacks may run concurrently on any thread and must not destroy a messenger.
Callback data is call-scoped. Its lifecycle does not belong in the
plugin operation table or a persistence context; see [debug ABI](../crates/core/src/runtime_abi/debug.rs).

## Borrowed metadata storage

`NcStaticUtf8` is `(*const u8, u32)`; `NcUtf8View` is `(*const u8, usize)`.
Neither owns storage or retains a library. `NcStaticUtf8::as_str` is unsafe:
UTF-8 is checked, but readable backing storage and its returned lifetime remain
caller obligations. Static/pinned descriptor graphs must retain names, signature
bytes, dependency arrays and code; a static outer reference does not prove raw
children are static. Copy callback metadata needed after a callback. See the
[text/lifetime table](../crates/core/README.md#text-bytes-and-borrowed-storage).

## Native and static composition

The SDK provides typed wrappers over the selected host's C service graph.
Native and browser applications link the `neocogi_com_host` rlib and can
register linked plugin descriptors. Native applications can also load
plugin libraries exporting `nc_get_plugin_descriptor`. Both operations
use the linked host's registry. Native plugin mappings stay process-pinned
through final object and weak release. Linked host state, tables and callback
code outlive main in the process or Wasm instance.
See the [native guide](guides/COM_NATIVE.md).

## Independent-build compatibility

The Rust compiler versions on the two sides can be selected independently.
The interoperability contract requires a matching target C ABI, native ABI
version, and exact generated signatures and wire obligations. Different
SDK policies must accept the same representable matched inline data.
During ABI v4 WIP rebuild every participant from the same revision after
each change. Ordinary and scoped signature modes changed together.
Reject stale digests before dispatch. The readable version header alone
cannot distinguish every incompatible WIP bootstrap table. The fixed
header identifies the record before version validation. Only the documented C
calling conventions and layouts cross the boundary. Allocation and cleanup stay
with the allocating module.
Optimization, LTO and panic settings can differ under those same rules.

The unpublished Rust [`xtask`](../tools/xtask/README.md) owns the independent
build and execution policy using installed Rustup toolchains and the platform's
native compiler/linker. An unpublished final test fixture owns its host
implementation; no additional production registry is introduced. From the repository root, run:

```sh
cargo xtask compatibility --suite cross-version --report com-cross.json
cargo xtask compatibility --suite build-flags --report com-flags.json
cargo xtask compatibility --suite linked --report com-linked.json
cargo test -p xtask --locked
cargo xtask workspace
```

The matrix is deliberately explicit, rather than a claim that every possible
compiler flag is interchangeable:

| Case | Host and its runtime | Plugins |
| --- | --- | --- |
| linked | stable, debug | stable, debug |
| stable-host | stable, debug | nightly, release, abort, fat LTO, randomized private layout |
| nightly-host | nightly, release, abort, thin LTO, randomized private layout | stable, debug |
| stable-release | stable, release, unwind, thin LTO | stable, release, abort, fat LTO |

Unspecified panic/LTO settings are unwind/off. Randomization uses seed 107.
`cross-version` executes the two mixed-compiler rows; `build-flags` adds
`stable-release`. `linked` executes ordinary C-layout, checked-value,
recursive-interface, output-completion and lifetime regressions, then the complete
factory/persistence suites through the independent
[`host-runtime` final fixture](../tests/com/integration-tests/fixtures/host-runtime/Cargo.toml).
The ordinary test roots reuse those case files. The default COM test package
includes the host for bootstrap and integration coverage. For a pure run, use
the explicit selection shared by the [native ABI list and Miri subset](../tools/xtask/src/compatibility.rs).
For example, to run the weak reference suite on its own, use

```sh
cargo test --locked -p neocogi-com-tests --no-default-features --features std,macros \
  --test weak_com --message-format=json-render-diagnostics -- --test-threads=1
```

Linked and sanitizer runs require Cargo to report the selected test executable
and the SDK library without `runtime`. Any host artifact or runtime-enabled SDK
fails that pure invocation, including on cache hits. The independent host fixture
must report both the host and the runtime-enabled SDK. This verifies which
dependencies Cargo built or reused. It does not measure the linked binary size.

On Linux GNU, macOS and Windows, `linked` requires the native getter-origin
case in its complete `plugin_inspection` run. On Windows it also requires
`windows_native_paths_and_dependency_search_are_explicit` in the complete
`windows_plugin_paths` run. One fixture build per parent invocation supplies
the genuinely imported helper and same-name alternative. Fresh bounded children
test search layouts, native Unicode/NUL/empty/missing paths, callback inspection,
and mandatory loading. Initializer marker positive/failure controls distinguish
rejection from already-executed code; mandatory failure is compared with an
isolated abort from the same test binary. Native Windows execution of this Rust
loader suite is required for publication; cross-checking and Wine probes only
provide supporting evidence.

Exact names, nonempty execution and actual Cargo artifacts are checked. Installing
nightly or finding a successfully compiled binary never passes a compatibility case.

Stable/nightly are rolling selectors, independent of the COM crates' declared
Rust 1.85 minimum. The Linux SDK job runs the floor suite sequentially:

```sh
rustup toolchain install 1.85.0 --profile minimal
cargo xtask msrv
```

That suite checks all COM/IDL/inspector targets and features, library tests,
normative ABI snippets, inspector binary tests, and the facade/core feature
variants. It also discovers and executes exact required semantic cases and then
the complete `interface_wrappers` and `implementation_threading` targets, capability checks,
checked values, output buffers/completion and generated unit values. Parser
qualification additionally requires exact receiver-lifetime, unsupported-annotation,
type/integer syntax rejection and multipart source-diagnostic cases before running
the complete parser target. Snapshot diagnostics remain in stable qualification.
Logical module-name/span parser cases are also required, and the existing full
library phase must execute the named independent SharedSources consumer. Its
real calls cover imported and qualified types in legal weak/underscore namespaces.
Archives require the same shipped consumer alongside the older imported-implementation
operation; neither can be ignored or absent behind a broad passing test count.
The cross-compiler native-loader cases run in the Linux safety job. Qualification
uses one test thread while Cargo selects build parallelism. The workspace, linked,
and 32-bit gates require named success for both native C protocol directions and
the portable fixed-array wire case within the complete fixture run. The 32-bit gate queries the selected compiler's
target configuration before building.

Reports record `rustc -vV` for every selected compiler plus each role's exact
profile, panic and LTO policy. A writable report changes to `running` before
source preparation and to `failed` on preparation, execution or cleanup errors,
retaining completed case evidence. `passed` and the human success message are
published only after source cleanup finishes. Interrupted work can remain
`running`; report-write errors fail the command. Relative report paths belong to
the caller's working directory. The platform must permit native execution with
matching host triples. Linux, macOS
and Windows plugin artifact names are handled. No COM runtime import library
is needed. Platform qualification
comes from executing its CI row, not from another platform's successful build.

The Windows and macOS jobs retain their linked-suite JSON as Actions artifacts
named for the native OS, architecture, checkout SHA and run attempt. Reports live
outside the temporary build targets and upload on failure as well as success;
missing reports fail retention. A receipt closes native qualification only when
its status is `passed` and its matching run/revision context shows complete native
execution. A cancelled run or detached JSON is insufficient evidence.

## What one case does

1. Validate installed compilers and matching native C ABI; remove ambient build
   and loader overrides.
2. Build plugin A, independent peer B, and the host in separate targets with
   explicit compiler/profile policies. The host owns its runtime; plugins do not.
3. Require each exact nonempty artifact, copy it and clean its build target.
   The relocated sample contains exactly one executable and two plugins.
4. In linked/instrumented rows, build the maintained host-runtime test fixture.
   Its committed lockfile and actual Cargo manifest/source/kind fields identify
   both exact test executables, whether fresh or cached. Copy and clean them.
5. Discover exact sentinels and execute both unfiltered suites single-threaded
   after build outputs are gone. Check unchanged executable hashes. Counts alone
   cannot establish that the maintained bodies executed.
6. Run the [sample host](../examples/com-host/src/main.rs) without COM
   loader paths. B publishes a marker visible to the host and acquires A through
   its supplied handle. The host checks conflict rejection preserves its catalog.
7. Require successful exit and the marker emitted after all behavioral assertions.
   Reports distinguish ordinary tests, host-runtime cases and independent plugins.

The independent sample exercises typed factory construction, inherited interface
calls, shared-implementation state changes, domain notifications delivered into the host's concrete queue,
canonical weak-origin identity, fresh copied output (nested enum/boolean and short
prefix) through ABI v4, transfer of a boxed mount with shared and mutable child
borrows, implementation-side destruction of the child after host release, persistence
through implementation-owned byte buffers,
restoration through the plugin's private class reader, promotion while live,
and failed promotion after final object release. All assertions execute in
release/abort builds. Normal completion crosses calls in both directions; panic
settings are build policies, not permission to unwind over a COM call.

Both compiler directions also run a separate
[SDK limits fixture](../tests/com/integration-tests/fixtures/sdk-limits/schemas/probe.ncidl).
The stable build uses a disposable SDK copy with its default acquisition
count reduced to 64. The nightly build keeps the normal default. Each
generates its own bindings. The relocated host acquires the plugin by
exact interface identity and checks scalar, plain and tagged fixed-array
returns, a copied enum, direct buffers and converted buffers. Only a
deliberate local copy of a dynamic record fails on the limited side. A
prepared reference crosses either way. Each report records which side
observed the smaller limit and the number of provider body entries.

Native C layout and malformed copied/nested boolean values are separate explicit
checks in `linked`, as are the runtime-free unique-owner and weak-lifetime test
targets. The relocated sample establishes cross-plugin authority; the final fixture
executes the complete factory and persistence cases with host-owned services.
The monolith remains a separate integration test because it runs without any
native NeoCogi plugin library.

## Entry points, safety checks and CI

`cargo xtask compatibility --suite NAME` selects the same Rust-owned policy on
Linux, macOS and Windows. `--report PATH` retains the invocation's evidence.
The Python driver and shell/PowerShell entry points have been removed; tasks
invoke subprocess argument vectors directly. Temporary sources and their nested
temporary directories use a canonical system temporary parent outside the checkout.
Archive sources reuse that parent. Build outputs and task scratch use the checkout's
`target/xtask-work` directory. Both owners are explicitly retired before success.
The runner forces one test thread in children, including compiler-spawning
tests. Cargo uses its normal build
parallelism and honors a caller's build-job configuration; no one-job cap is imposed.
The checkout, copied source and archive workspaces exclude their `target` and
`tmp` subtrees from Cargo workspace membership. In child processes, `TMPDIR`, `TMP`
and `TEMP` point to that source owner's `tmp`. Generated Cargo projects such as
Miri's sysroot builder therefore remain independent of every enclosing workspace
during Cargo's ancestor search, even when the interpreter cache is empty.

`cargo xtask compatibility --suite safety` requires nightly with `miri` and
`rust-src` installed. It discovers and interprets the COM core, runtime,
and facade library tests, plus current `implementation_state`, `com_main`, `borrowed_values`, `interface_wrappers`,
`checked_values`, `foundation_values`, `array_construction`, `output_buffers`,
`output_completion`, `exclusive_com` and `weak_com` targets.
The interpreter uses smaller inputs for large buffer traversals. The
linked, ASan and TSan suites retain the full sizes. Miri exercises
allocation denial on both sides of a box transfer, prepared output
forwarding, invalid active fields and excessive counts. Its only explicit
test-name exclusion is the handle-method inventory audit, which parses
repository sources outside Miri's isolation. Native tests retain that
audit and the separate stack watchdog. The safety report records the
selected targets and required successful executions.
Final runtime test executables explicitly select their implementation because Miri interprets pure Rust and
cannot load native plugins.
That is a different check from executing the real shared-library boundary.

`cargo xtask compatibility --suite sanitizers` executes address and then
thread instrumentation and failing on either error. The `address` and `thread`
suites also run individually. These require nightly `rust-src` and
`x86_64-unknown-linux-gnu`. Each rebuilds the standard library, runtime, host,
plugin and test harnesses under the same sanitizer. Instrumented executables
export sanitizer hooks before linker section collection: a later-loaded plugin
may need a hook that the host itself never called. Without that export,
ThreadSanitizer tests could pass before plugin acquisition failed on an undefined
`__tsan_atomic64_exchange`. The pure targets in `ABI_TESTS` and the three intentionally
embedded library suites retain their ordinary mode under instrumentation. The
two independent factory/persistence targets own their instrumented host runtime
and run after build cleanup without any COM runtime library. The
relocated example then executes without its build targets. Native-C layout
checks remain in `linked`, since this driver does not instrument the C compiler.
Leak reporting is disabled for sanitizer execution because successful plugin
libraries and process runtime registrations intentionally remain pinned. Address
and data-race checks remain enabled. Miri receives no suppression flags.

ThreadSanitizer cannot observe a standalone acquire fence. The `thread`
suite passes `--cfg=neocogi_com_tsan` to all target builds so Core uses an
acquire load of the same counter on the final strong or weak release.
Include that flag when reproducing the suite manually. Ordinary builds and
Miri retain the acquire fences. Both Miri and ThreadSanitizer require the
two final-release visibility tests and the concurrent weak-release test.

```sh
rustup toolchain install nightly --component miri --component rust-src
cargo xtask compatibility --suite safety --report com-miri.json
cargo xtask compatibility --suite address --report com-asan.json
cargo xtask compatibility --suite thread --report com-tsan.json
```

Missing components, unsupported sanitizer targets, discovery mismatches and
instrumentation errors fail the invocation; they are never silently skipped.
The combined sanitizer report records both cases and is successful only after
both complete. Temporary targets are deleted even when verification fails;
passing native roles also run explicit `cargo clean` after copying. Miri's task
owns its private temporary target, not the user's shared interpreter sysroot
cache; cleanup leaves that shared compiler cache intact.

[CI](../.github/workflows/rust.yml) uses four jobs without matrix expansion.
The Linux SDK job runs quality, workspace/release tests, Rust 1.85, archive
qualification and the linked row. A second Linux job runs the three mixed-build
rows, Miri, AddressSanitizer and ThreadSanitizer sequentially. macOS and Windows
have one linked job each. All three native platforms run the checkout inspector
integration cases for relocated plugins, Unicode paths, dependency plans and
exact root mismatches. Linux also compares the inspector's min-size diagnostics
and exercises native paths with invalid UTF-8 bytes. Grouped Linux checks still run after an earlier check
fails, unless the run is cancelled; each failure keeps the job unsuccessful.
A platform job is not evidence until it actually runs successfully; local Linux
validation does not imply macOS/Windows execution.

The Linux SDK job runs Core, SDK and host library tests in release mode.
Select Core directly so Cargo runs its lifetime tests.

```sh
cargo test -p neocogi-com -p neocogi-com-sdk -p neocogi-com-host --lib --release --locked -- --test-threads=1
```

Optimized library tests exercise the actual shared count bounds, including the last
available owner, capped diagnostics, non-unwinding exhaustion, and terminal
promotion. Generated and native tests exercise explicit credits, exact interface
lookup, and cleanup through the original allocation before and after expiration.
Miri skips process-abort probes. The interpreter can check the header-free borrow
and the original owning pointers used for implementation-local cleanup.

## Published archive validation

Run `cargo xtask packages` with Rust 1.85 installed. It creates
real Cargo archives for the [published SDK inventory](../tools/xtask/src/packages.rs), extracts them into a
fresh directory, and patches dependencies **only to those extracted archives**.
The temporary workspace contains only extracted packages and downstream consumers;
it inherits no package metadata from the checkout. Rust 1.85 checks all shipped
targets and runs shipped executable tests and runnable documentation examples.
An ordinary runtime build must produce its host
rlib; no COM runtime shared library is deployed. One temporary shared target
cache avoids retaining one copy per package and is removed after verification. The gate also builds a fresh consumer
with `build.rs`, generates an interface and executes its checked COM call. Runtime
and native compatibility checks follow the [current version table](#abi-identities-and-versions).
No-default and alloc-only facade checks cover the portable feature boundary. CI runs this same gate.

The unpublished `neocogi-com-tests` package at `tests/com` owns integration
fixtures, their generation and five executable Cargo examples. The facade has
no build script or compiler build dependencies. A standalone no-default facade
consumer's normal/build dependency graph excludes the IDL compiler and its
syntax/printing dependencies. Default macro consumers still compile the backend
for macro expansion. Run a checkout example with
`cargo run -p neocogi-com-tests --example calculator`.

Archive qualification copies the authoritative `strings_and_bytes` source and
schema from that test owner into a temporary downstream consumer. It runs against
extracted SDK archives, without the unpublished package, checking the string
prefix, borrowed-byte call, complete 8/8/7-byte stream and terminal empty chunk.

IDL, the test assembly and inspector repository integration suites inspect sibling packages,
current guide examples or nested native fixture workspaces. Their source files
stay in checkout CI under the unpublished `neocogi-tooling-tests` owner. The IDL
and inspector packages disable integration-test discovery and exclude those
sources from registry archives; packaging therefore omits no discovered targets.
The tooling owner explicitly registers the same sources without moving fixtures. Package-local unit tests remain
included. Compiler backend printer fixtures belong to the IDL archive; the core handle
source audit belongs to core. The small subprocess helper is deliberately local
to each owning package rather than requiring a published test-support crate.

IDL owns the shared `codegen` module used for both generated contracts and the
thin procedural macro crate. There is no separately published backend package.
The dependency order remains acyclic: core → IDL → macros → facade. Generation
and macro expansion run on the build machine; runtime peers receive compiled
bindings and access to the host's one registry.

The IDL package's backend executable tests create an ordinary matching-version facade
consumer. Cargo metadata supplies the selected core/facade source locations;
there is no `../core` or `../api` convention. In a checkout it reuses Cargo's
workspace package. Archive validation supplies all SDK archives through normal
patch configuration; after publication the same consumer resolves the published
version. These checks require that matching SDK and its registry dependencies
be available offline. They do not introduce a production IDL-to-facade dependency
or a cyclic publication order.

### Evidence limits

The commands above define acceptance; their presence is not a passing result.
Record actual source, compiler/profile/features, platform, executed/ignored cases
and limitations with each run. Native C layout, relocated shared ownership,
Miri, sanitizers, compiler floor and extracted archives are distinct scopes.
Dated runs and old specifications remain retrievable in Git, not as competing
normative files. Validation owns procedures;
review history owns recorded dispositions.
No historical test counts are promoted to acceptance for the current ABI candidate.

## Related contracts


- [COM overview and executed factory example](COM.md): contract authoring,
  implementations, plugin export and bootstrap.
- [IDL language and generation](contracts/IDL_MODULES.md): accepted syntax,
  identities, revisions, value shapes and Cargo integration.
- [Component responsibilities](architecture/COM_DESIGN.md): build tools,
  implementations, runtime and application ownership.
- [Object/table representation](contracts/COM_INTERFACE_STORAGE.md): handle
  layout and the reason diamond inheritance does not require object headers.
- [Lifetime errors](contracts/COM_LIFETIME_ERRORS.md): dropped objects versus
  closed services and error propagation from live receivers.
- [Prepared output completion](contracts/COM_OUTPUT_COMPLETION.md): fallible
  preparation, move inputs, and grouped publication.
- [Recursive values](contracts/RECURSIVE_VALUE_CONTRACT.md): checked wire
  acquisition, recursion, budgets and metadata.
- [Value serialization formats](contracts/SERIALIZATION_FORMATS.md): COM format
  objects, typed construction, bounded sessions and independent-plugin checks.
- [Independent-build compatibility](#independent-build-compatibility): compiler/flag
  matrix, instrumentation and platform limits.
