# COM host

The host role belongs to this final executable. It uses `neocogi-com-sdk` as the
shared SDK for calling implementation interfaces and implementing observer callbacks.
See [host/caller/implementation roles](../../docs/COM.md#hosts-callers-and-implementations).

This executable explicitly owns `neocogi-com-host`. `#[com_main]` initializes
that selected host and supplies immutable access; plugin acquisition receives
the same services. The implementation has no implementation dependency.

This example uses static NCB helpers for its typed state and explicitly registers
that same static serialization plugin for host persistence in both object-plugin
linkage modes. Applications selecting a dynamic codec instead load
`nc-serialization` before persistence and omit the static codec.

See the [complete dynamic/static walkthrough](../com-plugin/README.md). Pure saved
state facts live in `support/extent_state.rs`; sharing them never links an implementation
into the dynamic executable.
