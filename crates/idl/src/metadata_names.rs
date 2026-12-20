//! IDL-owned Rust names shared by emission and source admission.

/// Value bindings introduced by generated code own this case-sensitive prefix.
pub(crate) const PRIVATE_BINDING_PREFIX: &str = "__nc_";

/// Raw Rust identifiers denote the same name in source and detached models.
pub(crate) fn is_private_binding(name: &str) -> bool {
    name.strip_prefix("r#").unwrap_or(name).starts_with(PRIVATE_BINDING_PREFIX)
}

/// Per-value reflection occupies the native value's inherent namespace.
pub(crate) const VALUE_METADATA_MEMBER: &str = "IDL_TYPE";
/// Interface authoring metadata occupies its generated ABI marker's namespace.
pub(crate) const INTERFACE_METADATA_MEMBER: &str = "IDL_INTERFACE";

/// Shared name table in the namespace of an ordinary generated module.
pub(crate) const MODULE_NAMES_MEMBER: &str = "IDL_NAMES";

/// Prefix for declaration statics. The suffix is the unchanged admitted IDL name.
pub(crate) const DEFINITION_PREFIX: &str = "__nc_idl_type_definition_";
