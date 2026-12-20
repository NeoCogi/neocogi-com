# ABI status

SDK `0.5.0-wip-alpha.1` uses **frozen ABI v4**. Read
[the current ABI specification](docs/abi.md) before changing ABI-facing code.

Keep `NC_COM_ABI_VERSION` at 4 for this release line. Incompatible changes to
native layouts, signatures, calling conventions, lifetime or ownership contracts
require a new ABI version and explicit maintainer direction. Preserve the fixed
`nc_get_plugin_descriptor` signature and readable marker/version header so
unsupported layouts can be rejected before use. `NC_COM_ABI_MAGIC` is the
permanent `NCBA` record marker from ABI v4 onward.

When upgrading from a pre-freeze v4 draft, regenerate all NCIDL bindings and
rebuild the host, all plugins and implementations, and all generated consumers
together. Drafts can advertise the same version as the frozen ABI.

Report every ABI change explicitly in the task conversation. List each changed
layout, signature or contract and state what must be regenerated and rebuilt.

Published SDK `0.4.0` uses ABI v3. Published SDK `0.3.0` uses ABI v2. Use their
release-tag specifications.

Review reports remain local and ignored; never commit them or put them in Git history.

# Lifetime ownership contract

Ownership policy is established by construction and the declared ABI input/result
contract. Shared raw weak inputs point to NcSharedLifetimeState; boxed ABI inputs
require boxed backing. Implementation metadata has no ownership tag. Do not reintroduce
raw expected-kind checks or mixed-policy rejection/cleanup dispatch: a wrong-policy
input violates its producer contract. Keep shape/interface checks, reference bounds,
terminal expiration and actual reader/writer admission. ABI v4 retains
the four-word type information introduced in ABI v3.
