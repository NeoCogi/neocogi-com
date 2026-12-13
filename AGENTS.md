# ABI development status

SDK `0.5.0-wip-alpha.1` uses **ABI v4, WORK IN PROGRESS (WIP)**. Read
[the current ABI specification](docs/abi.md) before changing ABI-facing code.

`NC_COM_ABI_VERSION` is the shared native compatibility version. Keep it at 4
throughout this WIP phase, including incompatible changes. After every ABI
change, rebuild the host, all plugins and implementations, and all generated
consumers together from the same revision. Keep the descriptor getter signature
and the fixed marker/version header readable so
older layouts can be rejected before use. `NC_COM_ABI_MAGIC` is the permanent
`NCBA` record marker from ABI v4 onward. It identifies the readable prefix and
does not track layout changes. Change the ABI version or freeze it only on
explicit maintainer direction.

Report every ABI change explicitly in the task conversation under
**🟥 ABI v4 WIP change**. List each changed layout, signature, or contract and
state what must be regenerated and rebuilt.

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
