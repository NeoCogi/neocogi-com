# COM host

The host role belongs to this final executable. It uses `neocogi-com-sdk` as the
shared SDK for calling implementation interfaces and implementing observer callbacks.
See [host/caller/implementation roles](../../docs/COM.md#hosts-callers-and-implementations).

This executable explicitly owns `neocogi-com-host`. `#[com_main]` initializes
that selected host and supplies immutable access; plugin acquisition receives
the same services. The implementation has no implementation dependency.

The host explicitly selects NCB and JSON from its linked serialization plugin.
It imports the object implementation's constructors through the registered
plugin in dynamic mode and through the linked table in monolith mode. Both
formats exercise the same saved fields and receive the host observer queue as
the construction context at restore time.

The dynamic executable links the shared NCIDL contracts and obtains the private
class metadata and constructor from the loaded plugin. See the complete
[dynamic and static walkthrough](../com-plugin/README.md).
