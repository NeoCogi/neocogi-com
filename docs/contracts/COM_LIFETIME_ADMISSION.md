# Typed lifetime contracts

ABI v4 keeps a three-word shared header for every shared allocation, a one-word
boxed metadata prefix and four-word `NcObjectTypeInfo`. Shared owner and lender records carry the object and selected method table. Rebuild hosts and
providers from the same SDK revision. [Current ABI authorities](../abi.md#abi-identities-and-versions)

## Ownership is a precondition

The allocation's construction and the declared slot establish ownership. A
shared header counts strong and weak owners. A boxed prefix locates immutable
provider metadata. Neither carries a runtime ownership tag. An unsafe raw
producer supplies the declared backing and keeps its code live even when the
receiver rejects the proposed method table's identity.

| Operation | Producer or lender proof | Checked behavior |
| --- | --- | --- |
| Shared owner transfer | A complete `NcRawSharedOwner` transfers one strong reference on the original common shared header. | Check pair shape and exact method identity. Adopt one transferred credit on success and release a complete rejected record through its original header. |
| Retainable shared loan | `NcRawSharedLender` lends the live source and coherent shared backing throughout acquisition. | Admit shape and exact identity before publishing an `NcSharedLender`. Rejection leaves the count unchanged. Acquiring from the admitted lender adds one independent owner. |
| Shared raw weak | `NcSharedWeakRaw.control: *mut NcSharedLifetimeState` points to retained shared backing. | Check presence and exact interface. Failed owned adoption releases one shared weak. Admit an exact borrowed token as `NcSharedWeakLender` before typed decode. |
| Boxed owner transfer | The complete pair transfers a genuine boxed allocation with a readable table. | Check pair shape and both incoming and canonical identity. Release a complete rejected transfer through boxed allocation metadata. |
| Ordinary method loan | The live lender grants the declared shared or exclusive target access. | Check shape and exact signed interface. The table selects dispatch within the lifetime of that loan. Acceptance and rejection both leave ownership untouched. |
| Typed handle or matched callback | Construction, an existing owner or the unsafe matched native contract. | Operate on the declared backing directly. |

Wrong-policy tokens violate the producer contract. Do not classify them using
metadata or function addresses. A null required record or a partial record
returns `NC_E_POINTER` without dereferencing its pointers or changing ownership.
An optional slot uses tag zero for absence. Tag zero and unknown tags skip
the payload. Tag one requires a complete loan pair or a typed owner.
Successful typed handles keep both pointer words
non-null through cloning, reborrowing and encoding. At a checked raw boundary,
admit the pair once and use the admitted pair for exact identity and the slot's
ownership operation. The shape check establishes only which words are present.

## Interface validation is independent

Shared selection resolves the full IID and digest in the original allocation's
catalog without retaining. An owning query retains once after success. A support
check stops at lookup. Checked shared adoption preserves the incoming callable
table. Its exact identity must be present in the allocation's catalog, including
when the producer supplies an alternate exact table. An exact same-interface
query keeps that callable table and changes only ownership.
Its last strong release destroys the original concrete value regardless of
which table accompanied that owner.

### Checked boxed transfers

A checked boxed owner validates the incoming table's exact identity and the
allocation's canonical catalog separately, then caches the canonical table.
Equivalent copied tables with the same identity are allowed. A matching
incoming table cannot establish canonical membership by itself.

A boxed input transfers its pair by value at dispatch. The thunk settles every
genuine transfer before any early return. Adopted boxes drop on rejection.
`ComBox::from_raw` requires the caller to establish both words, exact
identity, boxed backing and custody. It preserves those words directly.
In checked optional slots, tag zero denotes absence before any payload access.
A selected raw pair with either word null is rejected.
[By-value boxed arguments](../abi.md#by-value-boxed-arguments)

## Destruction and weak retention

Boxed release consumes the sole owner after its loans end. The allocating
provider destroys the value and frees its storage. Native callers uphold owner
uniqueness and joint access rules for the receiver, arguments and result loans.

Weak promotion acquires a nonzero strong count before exact lookup. Zero is
terminal and takes precedence over interface negotiation. Failed lookup drops
the acquired owner and can start final destruction while the calling weak is
still borrowed. The implicit weak reference retains storage through destruction.
The allocating provider frees storage on final weak release. Retains remain
bounded and exhaustion terminates before an uncounted owner can reach a caller.

Copy any cleanup callbacks needed before invoking them. Rust references into
storage must end before it is destroyed or freed. [Lean models](../../proof/README.md)
