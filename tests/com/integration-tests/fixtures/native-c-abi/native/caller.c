#include "shared_object.h"
#include <stdlib.h>
#include <string.h>

typedef NcRawInterface IUnknown;
typedef struct NcStaticUtf8 NcStaticUtf8;
typedef struct NcMethodDescriptor NcMethodDescriptor;
typedef struct NcInterfaceDescriptor NcInterfaceDescriptor;
typedef struct NcPluginDescriptor NcPluginDescriptor;
typedef struct INativeValueAbi INativeValueAbi;
typedef struct INativeValueVTable INativeValueVTable;
typedef struct INativeCalculatorAbi INativeCalculatorAbi;
typedef struct INativeCalculatorVTable INativeCalculatorVTable;

_Static_assert(NC_COM_ABI_MAGIC == RUST_NC_COM_ABI_MAGIC, "C and Rust use the same permanent header marker");
_Static_assert(NC_COM_ABI_VERSION == RUST_NC_COM_ABI_VERSION, "header and Rust version match");
_Static_assert(sizeof(NcAbiDigest) == sizeof(void *), "signature view must be one pointer");

struct NcStaticUtf8 {
    const uint8_t *data;
    uint32_t len;
};

/* Method metadata uses raw integer tags so unknown values stay representable. */
typedef struct NcAbiPassingDescriptor {
    uint32_t tag;
} NcAbiPassingDescriptor;

typedef struct NcAbiTypeDescriptor {
    uint32_t tag;
    NcAbiDigest aggregate_signature;
    NcInterfaceId interface;
} NcAbiTypeDescriptor;

typedef struct NcMethodParamDescriptor {
    NcStaticUtf8 name;
    NcAbiPassingDescriptor passing;
    NcAbiTypeDescriptor ty;
} NcMethodParamDescriptor;

typedef struct NcMethodReturnDescriptor {
    NcAbiPassingDescriptor passing;
    NcAbiTypeDescriptor ty;
} NcMethodReturnDescriptor;

struct NcMethodDescriptor {
    NcStaticUtf8 name;
    uint32_t receiver;
    uint32_t param_count;
    const NcMethodParamDescriptor *params;
    NcMethodReturnDescriptor returns;
};

struct NcInterfaceDescriptor {
    NcGuid interface_id;
    NcStaticUtf8 qualified_name;
    NcAbiDigest abi_signature;
    NcInterfaceId base;
    uint32_t method_count;
    const NcMethodDescriptor *methods;
};

typedef struct NcUtf8View { const uint8_t *data; size_t len; } NcUtf8View;
typedef size_t NcPluginRegistration;
typedef struct NcFactoryInfo { NcInterfaceId interface; } NcFactoryInfo;
typedef struct NcPluginDependencyDescriptor { NcGuid plugin_id; } NcPluginDependencyDescriptor;
typedef struct NcPluginInfo {
    NcGuid plugin_id;
    NcUtf8View qualified_name, version, library_path;
    NcFactoryInfo factory;
    const NcPluginDependencyDescriptor *dependencies;
    size_t dependency_count;
    NcPluginRegistration registration;
} NcPluginInfo;

_Static_assert(sizeof(NcRawSharedOwner) == 2 * sizeof(void *), "strong owner size");
_Static_assert(sizeof(NcRawSharedBorrow) == sizeof(NcRawSharedOwner), "borrow size");
_Static_assert(_Alignof(NcRawSharedOwner) == _Alignof(IUnknown), "owner alignment");
_Static_assert(offsetof(NcRawSharedOwner, view) == 0, "owner view offset");
_Static_assert(offsetof(NcRawSharedBorrow, view) == 0, "borrow view offset");

/* Status selects the live union member. Success transfers one owner. */
typedef struct NcFactoryResult {
    NcStatus status;
    union { NcRawSharedOwner owner; uint8_t inactive[sizeof(NcRawSharedOwner)]; } payload;
} NcFactoryResult;

_Static_assert(offsetof(NcFactoryResult, payload) == sizeof(void *), "factory result payload alignment");
_Static_assert(sizeof(NcFactoryResult) == 3 * sizeof(void *), "factory result size");

typedef struct NcBoundFactory {
    const void *context;
    NcFactoryResult (*acquire)(const void *);
} NcBoundFactory;
_Static_assert(sizeof(NcBoundFactory) == 2 * sizeof(void *), "binding size");
_Static_assert(offsetof(NcBoundFactory, acquire) == sizeof(void *), "binding callback offset");

/* Host operations exercised by this fixture have their exact C signatures. */
typedef struct NcPluginApi {
    size_t size;
    NcStatus (*register_plugin_descriptor)(const NcPluginDescriptor *, NcPluginInfo *);
    NcStatus (*load_plugin_library_utf8)(const uint8_t *, size_t, NcPluginInfo *);
    NcStatus (*bind_factory_plugin)(NcPluginRegistration, NcInterfaceId, NcBoundFactory *);
    NcStatus (*plugin_info)(NcGuid, NcPluginInfo *);
    size_t (*plugin_count)(void);
    NcStatus (*plugin_infos)(NcPluginInfo *, size_t, size_t *);
    void (*inspect_plugin_library_utf8)(void);
} NcPluginApi;

typedef struct NcDebugApiPrefix {
    size_t size;
    void (*create_messenger)(void);
} NcDebugApiPrefix;

/* Host access groups immutable tables; it owns no C registry allocation. */
typedef struct NcPersistenceApi NcPersistenceApi;
typedef struct NcPersistenceContext NcPersistenceContext;
typedef struct NcPersistenceLimits {
    size_t bytes, elements, value_depth, values, objects, object_depth, types, references, pending_weaks, decoded_text_bytes;
} NcPersistenceLimits;

typedef NcStatus (*NcReadArc)(NcRawInterface, NcRawSharedOwner *);
typedef NcStatus (*NcReadBox)(NcRawInterface, NcRawInterface *);
typedef struct NcArcReadEntry {
    const NcObjectTypeInfo *type_info;
    NcGuid saved_alias;
    const uint8_t *input_schema;
    size_t input_schema_len;
    NcReadArc read;
} NcArcReadEntry;
typedef struct NcBoxReadEntry {
    const NcObjectTypeInfo *type_info;
    NcGuid saved_alias;
    const uint8_t *input_schema;
    size_t input_schema_len;
    NcReadBox read;
} NcBoxReadEntry;
typedef struct NcPersistenceConstructors {
    size_t size;
    NcGuid plugin_id;
    const NcArcReadEntry *arcs;
    size_t arc_count;
    const NcBoxReadEntry *boxes;
    size_t box_count;
} NcPersistenceConstructors;

_Static_assert(sizeof(NcPersistenceLimits) == 10 * sizeof(size_t), "persistence limit size");
_Static_assert(offsetof(NcPersistenceLimits, decoded_text_bytes) == 9 * sizeof(size_t), "decoded text byte limit");
_Static_assert(sizeof(NcArcReadEntry) == sizeof(NcGuid) + 4 * sizeof(void *), "shared entry stride");
_Static_assert(sizeof(NcBoxReadEntry) == sizeof(NcArcReadEntry), "box entry stride");
_Static_assert(offsetof(NcArcReadEntry, read) == sizeof(NcGuid) + 3 * sizeof(void *), "shared reader offset");
_Static_assert(offsetof(NcBoxReadEntry, read) == offsetof(NcArcReadEntry, read), "box reader offset");

typedef struct NcRawBoxedBorrow {
    NcRawInterface view;
} NcRawBoxedBorrow;
struct NcPersistenceApi {
    size_t size;
    NcStatus (*create_context)(NcPersistenceContext **);
    void (*destroy_context)(NcPersistenceContext *);
    NcStatus (*register_arc)(NcPersistenceContext *, const NcArcReadEntry *);
    NcStatus (*register_box)(NcPersistenceContext *, const NcBoxReadEntry *);
    NcStatus (*import_static)(NcPersistenceContext *, const NcPersistenceConstructors *);
    NcStatus (*restore_arc)(const NcPersistenceContext *, NcRawSharedBorrow, NcRawSharedBorrow, const uint8_t *, size_t, NcPersistenceLimits, NcRawSharedOwner *);
    NcStatus (*restore_box)(const NcPersistenceContext *, NcRawSharedBorrow, NcRawSharedBorrow, const uint8_t *, size_t, NcPersistenceLimits, NcRawInterface *);
    NcStatus (*save_arc)(const NcPersistenceContext *, NcRawSharedBorrow, NcRawSharedBorrow, NcPersistenceLimits, NcRawInterface *);
    NcStatus (*register_plugin)(NcPersistenceContext *, const NcPluginApi *, NcPluginRegistration);
    NcStatus (*save_box)(const NcPersistenceContext *, NcRawSharedBorrow, NcRawBoxedBorrow, NcPersistenceLimits, NcRawInterface *);
};
typedef struct NcHostApi {
    size_t size;
    uint32_t abi_magic, abi_version;
    const NcPluginApi *runtime;
    const NcDebugApiPrefix *debug;
    const NcPersistenceApi *persistence;
} NcHostApi;
typedef NcFactoryResult (*NcAcquirePluginFactory)(const NcHostApi *);

struct NcPluginDescriptor {
    uint32_t abi_magic, abi_version;
    NcGuid plugin_id;
    NcStaticUtf8 qualified_name, plugin_version;
    uint32_t dependency_count;
    const NcPluginDependencyDescriptor *dependencies;
    NcInterfaceId root_factory;
    NcAcquirePluginFactory acquire;
};

_Static_assert(offsetof(NcPluginDescriptor, abi_magic) == 0, "descriptor marker prefix");
_Static_assert(offsetof(NcPluginDescriptor, abi_version) == 4, "descriptor version");
_Static_assert(offsetof(NcHostApi, abi_magic) == sizeof(size_t), "host marker prefix");
_Static_assert(offsetof(NcHostApi, abi_version) == sizeof(size_t) + sizeof(uint32_t), "host version");
_Static_assert(sizeof(NcHostApi) == (sizeof(void *) == 8 ? 40 : 24), "host C layout");

_Static_assert(sizeof(NcSharedWeakRaw) == sizeof(void *), "weak token must be one pointer");
_Static_assert(offsetof(NcSharedWeakRaw, control) == 0, "shared weak token starts at its header pointer");
_Static_assert(sizeof(IUnknownVTable) == sizeof(void *), "root identity prefix size");

static int exact_identity(const IUnknownVTable *table, const NcInterfaceId *expected) {
    return table && table->interface_id && table->interface_id->abi_signature.digest &&
        expected->abi_signature.digest &&
        memcmp(&table->interface_id->iid, &expected->iid, sizeof(NcGuid)) == 0 &&
        memcmp(*table->interface_id->abi_signature.digest, *expected->abi_signature.digest, 32) == 0;
}

/* A raw borrowed/owned capability; ownership follows the enclosing operation. */
struct INativeValueAbi {
    void *object;
    const INativeValueVTable *vtable;
};

typedef struct NativeValueOwner {
    INativeValueAbi view;
} NativeValueOwner;
_Static_assert(sizeof(NativeValueOwner) == sizeof(NcRawSharedOwner), "typed shared owner size");

struct INativeValueVTable {
    IUnknownVTable unknown;
    NcStatus (*value)(void *self, int32_t *out);
};

/* A raw borrowed/owned capability; ownership follows the enclosing operation. */
struct INativeCalculatorAbi {
    void *object;
    const INativeCalculatorVTable *vtable;
};

typedef struct NativeAggregate {
    uint8_t tag;
    uint32_t count;
    uint64_t value;
} NativeAggregate;

struct INativeCalculatorVTable {
    /* The complete INativeValue contract is the physical prefix. */
    INativeValueVTable base;
    NcStatus (*add)(void *self, int32_t a, int32_t b, int32_t *out);
    NcStatus (*reset)(void *self);
    NcStatus (*make_value)(void *self, int32_t value, NativeValueOwner *out);
    NcStatus (*read_value)(void *self, INativeValueAbi value, int32_t *out);
    NcStatus (*sum_buffer)(
        void *self,
        uint64_t offset,
        uint64_t len,
        const uint8_t *input,
        uint64_t *out
    );
    NcStatus (*fill_buffer)(
        void *self,
        uint64_t offset,
        uint64_t len,
        uint8_t *output,
        uint64_t *written
    );
    NcStatus (*transform)(
        void *self,
        NativeAggregate input,
        NativeAggregate *out
    );
};

/* Selection compares all digest bytes and leaves strong ownership unchanged. */
int32_t nc_c_exercise_signature(
    NcRawSharedBorrow object,
    const NcInterfaceId *expected,
    NcStatus mismatch
) {
    uint8_t digest[32];
    memcpy(digest, *expected->abi_signature.digest, sizeof(digest));
    NcInterfaceId requested = *expected;
    requested.abi_signature.digest = (const uint8_t (*)[32])&digest;
    const IUnknownVTable *selected = NULL;
    if (nc_test_shared_select(object, &requested, &selected) != 0 ||
        !exact_identity(selected, &requested)) return 0;
    if (nc_test_shared_retain(object) != 2 ||
        nc_test_shared_release((NcRawSharedOwner){ object.view }) != 1) return 0;

    for (size_t index = 0; index < sizeof(digest); ++index) {
        digest[index] ^= 1;
        selected = object.view.vtable;
        NcStatus status = nc_test_shared_select(object, &requested, &selected);
        if (status != mismatch || selected) return 0;
        digest[index] ^= 1;
    }

    requested.abi_signature.digest = NULL;
    selected = object.view.vtable;
    NcStatus status = nc_test_shared_select(object, &requested, &selected);
    return status == mismatch && !selected;
}

typedef struct NativeCResults {
    int32_t sum;
    int32_t made_value;
    int32_t borrowed_value;
    int32_t reset_status;
    uint32_t add_ref_count;
    uint32_t release_extra_count;
    uint32_t release_query_count;
    uint32_t release_value_count;
    uint64_t buffer_sum;
    uint8_t filled_buffer[4];
    int32_t zero_copy_from_status;
    int32_t zero_copy_to_status;
    NativeAggregate aggregate;
} NativeCResults;

typedef struct NativeAbiLayouts {
    size_t interface_descriptor_size;
    size_t interface_qualified_name_offset;
    size_t interface_method_count_offset;
    size_t interface_methods_offset;
    size_t passing_size;
    size_t passing_align;
    size_t parameter_size;
    size_t parameter_type_offset;
    size_t return_size;
    size_t return_type_offset;
    size_t method_size;
    size_t method_return_offset;
    size_t runtime_plugin_register_offset;
    size_t runtime_plugin_count_offset;
    size_t runtime_plugin_info_offset;
    size_t runtime_size, runtime_plugin_infos_offset;
    size_t plugin_info_size, plugin_factory_offset, plugin_dependencies_offset, plugin_dependency_count_offset;
    size_t plugin_registration_offset, factory_result_size;
    size_t debug_first_function_offset;
    size_t descriptor_size, descriptor_plugin_id_offset, descriptor_acquire_offset;
    size_t host_size, host_abi_magic_offset, host_abi_version_offset;
    size_t host_runtime_offset, host_debug_offset, host_persistence_offset;
    size_t aggregate_size;
    size_t aggregate_align;
    size_t aggregate_count_offset;
    size_t aggregate_value_offset;
    size_t owner_size, owner_align, owner_view_offset;
    size_t shared_borrow_size, shared_borrow_align, shared_borrow_view_offset;
    size_t weak_size, weak_align, weak_control_offset;
    size_t type_info_size, type_info_align, boxed_header_size, boxed_header_align;
    size_t class_table_size, class_table_align, class_unknown_offset, class_type_id_offset, class_schema_offset, class_schema_len_offset;
} NativeAbiLayouts;

/* The ABI pair has no hidden allocation, header pointer, or ownership counter. */
_Static_assert(sizeof(IUnknown) == 2 * sizeof(void *), "raw capability must contain two pointer words");
_Static_assert(offsetof(IUnknown, object) == 0, "object is the first raw capability word");
_Static_assert(offsetof(IUnknown, vtable) == sizeof(void *), "vtable is the second raw capability word");

_Static_assert(sizeof(NcAbiPassingDescriptor) == 4, "passing descriptor size");
_Static_assert(_Alignof(NcAbiPassingDescriptor) == 4, "passing descriptor alignment");
_Static_assert(offsetof(NcAbiPassingDescriptor, tag) == 0, "passing tag offset");

_Static_assert(offsetof(NcInterfaceDescriptor, qualified_name) == 16,
    "NcInterfaceDescriptor.qualified_name ABI offset changed");
_Static_assert(offsetof(NativeAggregate, count) == 4,
    "NativeAggregate.count ABI offset changed");
_Static_assert(offsetof(NativeAggregate, value) == 8,
    "NativeAggregate.value ABI offset changed");
_Static_assert(sizeof(NativeAggregate) == 16,
    "NativeAggregate ABI size changed");

_Static_assert(offsetof(NcPluginApi, size) == 0,
    "NcPluginApi must begin with size");
_Static_assert(offsetof(NcPluginApi, register_plugin_descriptor) == sizeof(size_t),
    "NcPluginApi first callback offset changed");
_Static_assert(offsetof(NcDebugApiPrefix, create_messenger) == sizeof(size_t),
    "NcDebugApi prefix changed");

#if UINTPTR_MAX == UINT64_MAX
_Static_assert(sizeof(NcMethodParamDescriptor) == 64, "64-bit parameter descriptor size");
_Static_assert(sizeof(NcMethodReturnDescriptor) == 48, "64-bit return descriptor size");
_Static_assert(sizeof(NcMethodDescriptor) == 80, "64-bit method descriptor size");
_Static_assert(offsetof(NcMethodParamDescriptor, ty) == 24, "64-bit parameter type offset");
_Static_assert(offsetof(NcMethodReturnDescriptor, ty) == 8, "64-bit return type offset");
_Static_assert(offsetof(NcMethodDescriptor, returns) == 32, "64-bit return offset");
_Static_assert(sizeof(NcPluginApi) == 64,
    "64-bit NcPluginApi must contain eight words");
_Static_assert(sizeof(NcInterfaceDescriptor) == 80,
    "64-bit NcInterfaceDescriptor ABI size changed");
_Static_assert(offsetof(NcInterfaceDescriptor, method_count) == 64,
    "64-bit NcInterfaceDescriptor.method_count ABI offset changed");
_Static_assert(offsetof(NcInterfaceDescriptor, methods) == 72,
    "64-bit NcInterfaceDescriptor.methods ABI offset changed");
#elif UINTPTR_MAX == UINT32_MAX
_Static_assert(sizeof(NcMethodParamDescriptor) == 40, "32-bit parameter descriptor size");
_Static_assert(sizeof(NcMethodReturnDescriptor) == 32, "32-bit return descriptor size");
_Static_assert(sizeof(NcMethodDescriptor) == 52, "32-bit method descriptor size");
_Static_assert(offsetof(NcMethodParamDescriptor, ty) == 12, "32-bit parameter type offset");
_Static_assert(offsetof(NcMethodReturnDescriptor, ty) == 4, "32-bit return type offset");
_Static_assert(offsetof(NcMethodDescriptor, returns) == 20, "32-bit return offset");
_Static_assert(sizeof(NcInterfaceDescriptor) == 56,
    "32-bit NcInterfaceDescriptor ABI size changed");
_Static_assert(offsetof(NcInterfaceDescriptor, method_count) == 48,
    "32-bit NcInterfaceDescriptor.method_count ABI offset changed");
_Static_assert(offsetof(NcInterfaceDescriptor, methods) == 52,
    "32-bit NcInterfaceDescriptor.methods ABI offset changed");
#else
#error "native C ABI fixture supports only 32-bit and 64-bit targets"
#endif

/* Compare the target's complete identity as described in generated method metadata. */
static int metadata_matches_interface(const NcAbiTypeDescriptor *ty, const NcInterfaceId *expected) {
    const uint32_t interface_tag = 0x12;
    return ty->tag == interface_tag && ty->interface.abi_signature.digest &&
        expected->abi_signature.digest &&
        memcmp(&ty->interface.iid, &expected->iid, sizeof(NcGuid)) == 0 &&
        memcmp(*ty->interface.abi_signature.digest, *expected->abi_signature.digest, 32) == 0;
}

static int metadata_name_equals(NcStaticUtf8 name, const char *expected) {
    return name.data && name.len == strlen(expected) && memcmp(name.data, expected, name.len) == 0;
}

/* Walk consecutive methods and parameters through the actual Rust descriptor. */
int32_t nc_c_validate_calculator_metadata(const NcInterfaceDescriptor *descriptor, const NcInterfaceId *value) {
    const uint32_t void_tag = 0;
    const uint32_t value_tag = 0x01;
    const uint32_t out_tag = 0x02;
    const uint32_t com_ref_tag = 0x05;
    const uint32_t com_arc_out_tag = 0x06;
    const uint32_t i32_type = 0x09;
    if (!descriptor || descriptor->method_count != 7 || !descriptor->methods || !value) return 0;

    const NcMethodDescriptor *methods = descriptor->methods;
    const NcMethodDescriptor *add = &methods[0];
    const NcMethodDescriptor *reset = &methods[1];
    const NcMethodDescriptor *make_value = &methods[2];
    const NcMethodDescriptor *read_value = &methods[3];

    return metadata_name_equals(add->name, "add") &&
        add->param_count == 2 && add->params &&
        metadata_name_equals(add->params[0].name, "a") &&
        add->params[0].passing.tag == value_tag && add->params[0].ty.tag == i32_type &&
        metadata_name_equals(add->params[1].name, "b") &&
        add->params[1].passing.tag == value_tag && add->params[1].ty.tag == i32_type &&
        add->returns.passing.tag == out_tag && add->returns.ty.tag == i32_type &&
        metadata_name_equals(reset->name, "reset") &&
        reset->param_count == 0 && reset->returns.passing.tag == void_tag &&
        metadata_name_equals(make_value->name, "make_value") &&
        make_value->returns.passing.tag == com_arc_out_tag &&
        metadata_matches_interface(&make_value->returns.ty, value) &&
        metadata_name_equals(read_value->name, "read_value") &&
        read_value->param_count == 1 && read_value->params &&
        read_value->params[0].passing.tag == com_ref_tag &&
        metadata_matches_interface(&read_value->params[0].ty, value);
}

int32_t nc_c_validate_abi_layouts(const NativeAbiLayouts *layouts) {
    if (layouts == 0) {
        return 0;
    }

    return
        layouts->interface_descriptor_size == sizeof(NcInterfaceDescriptor) &&
        layouts->interface_qualified_name_offset == offsetof(NcInterfaceDescriptor, qualified_name) &&
        layouts->interface_method_count_offset == offsetof(NcInterfaceDescriptor, method_count) &&
        layouts->interface_methods_offset == offsetof(NcInterfaceDescriptor, methods) &&
        layouts->passing_size == sizeof(NcAbiPassingDescriptor) &&
        layouts->passing_align == _Alignof(NcAbiPassingDescriptor) &&
        layouts->parameter_size == sizeof(NcMethodParamDescriptor) &&
        layouts->parameter_type_offset == offsetof(NcMethodParamDescriptor, ty) &&
        layouts->return_size == sizeof(NcMethodReturnDescriptor) &&
        layouts->return_type_offset == offsetof(NcMethodReturnDescriptor, ty) &&
        layouts->method_size == sizeof(NcMethodDescriptor) &&
        layouts->method_return_offset == offsetof(NcMethodDescriptor, returns) &&
        layouts->runtime_plugin_register_offset == offsetof(NcPluginApi, register_plugin_descriptor) &&
        layouts->runtime_plugin_count_offset == offsetof(NcPluginApi, plugin_count) &&
        layouts->runtime_plugin_info_offset == offsetof(NcPluginApi, plugin_info) &&
        layouts->runtime_size == sizeof(NcPluginApi) &&
        layouts->runtime_plugin_infos_offset == offsetof(NcPluginApi, plugin_infos) &&
        layouts->plugin_info_size == sizeof(NcPluginInfo) &&
        layouts->plugin_factory_offset == offsetof(NcPluginInfo, factory) &&
        layouts->plugin_dependencies_offset == offsetof(NcPluginInfo, dependencies) &&
        layouts->plugin_dependency_count_offset == offsetof(NcPluginInfo, dependency_count) &&
        layouts->plugin_registration_offset == offsetof(NcPluginInfo, registration) &&
        layouts->factory_result_size == sizeof(NcFactoryResult) &&
        layouts->debug_first_function_offset == offsetof(NcDebugApiPrefix, create_messenger) &&
        layouts->descriptor_size == sizeof(NcPluginDescriptor) &&
        layouts->descriptor_plugin_id_offset == offsetof(NcPluginDescriptor, plugin_id) &&
        layouts->descriptor_acquire_offset == offsetof(NcPluginDescriptor, acquire) &&
        layouts->host_size == sizeof(NcHostApi) &&
        layouts->host_abi_magic_offset == offsetof(NcHostApi, abi_magic) &&
        layouts->host_abi_version_offset == offsetof(NcHostApi, abi_version) &&
        layouts->host_runtime_offset == offsetof(NcHostApi, runtime) &&
        layouts->host_debug_offset == offsetof(NcHostApi, debug) &&
        layouts->host_persistence_offset == offsetof(NcHostApi, persistence) &&
        layouts->aggregate_size == sizeof(NativeAggregate) &&
        layouts->aggregate_align == _Alignof(NativeAggregate) &&
        layouts->aggregate_count_offset == offsetof(NativeAggregate, count) &&
        layouts->aggregate_value_offset == offsetof(NativeAggregate, value) &&
        layouts->owner_size == sizeof(NcRawSharedOwner) &&
        layouts->owner_align == _Alignof(NcRawSharedOwner) &&
        layouts->owner_view_offset == offsetof(NcRawSharedOwner, view) &&
        layouts->shared_borrow_size == sizeof(NcRawSharedBorrow) &&
        layouts->shared_borrow_align == _Alignof(NcRawSharedBorrow) &&
        layouts->shared_borrow_view_offset == offsetof(NcRawSharedBorrow, view) &&
        layouts->weak_size == sizeof(NcSharedWeakRaw) &&
        layouts->weak_align == _Alignof(NcSharedWeakRaw) &&
        layouts->weak_control_offset == offsetof(NcSharedWeakRaw, control) &&
        layouts->type_info_size == sizeof(NcObjectTypeInfo) &&
        layouts->type_info_align == _Alignof(NcObjectTypeInfo) &&
        layouts->boxed_header_size == sizeof(NcBoxedLifetimeState) &&
        layouts->boxed_header_align == _Alignof(NcBoxedLifetimeState) &&
        layouts->class_table_size == sizeof(NcObjectUnknownVTable) &&
        layouts->class_table_align == _Alignof(NcObjectUnknownVTable) &&
        layouts->class_unknown_offset == offsetof(NcObjectUnknownVTable, unknown) &&
        layouts->class_type_id_offset == offsetof(NcObjectUnknownVTable, type_id) &&
        layouts->class_schema_offset == offsetof(NcObjectUnknownVTable, schema) &&
        layouts->class_schema_len_offset == offsetof(NcObjectUnknownVTable, schema_len);
}

static int failed(NcStatus status) {
    return status < 0;
}

NcStatus nc_c_exercise_calculator(
    NcRawSharedBorrow unknown,
    const NcInterfaceId *calculator_interface_id,
    NativeCResults *results,
    NcStatus pointer_status
) {
    if ((unknown.view.object == 0 || unknown.view.vtable == 0) || calculator_interface_id == 0 || results == 0) {
        return pointer_status;
    }

    memset(results, 0, sizeof(*results));

    const IUnknownVTable *selected = NULL;
    NcStatus status = nc_test_shared_select(unknown, calculator_interface_id, &selected);
    if (failed(status)) return status;
    if (!exact_identity(selected, calculator_interface_id)) return pointer_status;
    nc_test_shared_retain(unknown);
    INativeCalculatorAbi calculator = {unknown.view.object, (const INativeCalculatorVTable *)selected};
    NcRawInterface calculator_unknown = {calculator.object, selected};
    int32_t inherited = 0;
    if (calculator.vtable->base.value(calculator.object, &inherited) != 0 || inherited != 23) {
        status = -99;
        goto release_calculator;
    }

    results->add_ref_count =
        nc_test_shared_retain((NcRawSharedBorrow){ calculator_unknown });
    results->release_extra_count =
        nc_test_shared_release((NcRawSharedOwner){ calculator_unknown });

    status = calculator.vtable->add(calculator.object, 2, 3, &results->sum);
    if (failed(status)) {
        goto release_calculator;
    }

    results->reset_status = calculator.vtable->reset(calculator.object);
    if (failed(results->reset_status)) {
        status = results->reset_status;
        goto release_calculator;
    }

    NativeValueOwner value = {0};
    status = calculator.vtable->make_value(calculator.object, 42, &value);
    if (failed(status)) {
        goto release_calculator;
    }
    if (value.view.object == 0 || value.view.vtable == 0) {
        status = pointer_status;
        goto release_calculator;
    }

    status = value.view.vtable->value(value.view.object, &results->made_value);
    if (failed(status)) {
        goto release_value;
    }

    status = calculator.vtable->read_value(calculator.object, value.view, &results->borrowed_value);
    if (failed(status)) {
        goto release_value;
    }

    const uint8_t input[] = {1, 2, 3, 4};
    status = calculator.vtable->sum_buffer(
        calculator.object,
        15,
        sizeof(input),
        input,
        &results->buffer_sum
    );
    if (failed(status)) {
        goto release_value;
    }

    uint64_t written = UINT64_MAX;
    status = calculator.vtable->fill_buffer(
        calculator.object,
        7,
        sizeof(results->filled_buffer),
        results->filled_buffer,
        &written
    );
    if (failed(status) || written != sizeof(results->filled_buffer)) {
        goto release_value;
    }

    uint64_t zero_sum = UINT64_MAX;
    results->zero_copy_from_status = calculator.vtable->sum_buffer(
        calculator.object,
        0,
        0,
        0,
        &zero_sum
    );
    if (failed(results->zero_copy_from_status) || zero_sum != 0) {
        status = failed(results->zero_copy_from_status)
            ? results->zero_copy_from_status
            : pointer_status;
        goto release_value;
    }

    results->zero_copy_to_status = calculator.vtable->fill_buffer(
        calculator.object,
        0,
        0,
        0,
        &written
    );
    if (failed(results->zero_copy_to_status) || written != 0) {
        status = results->zero_copy_to_status;
        goto release_value;
    }

    const NativeAggregate aggregate = {3, 5, 11};
    status = calculator.vtable->transform(
        calculator.object,
        aggregate,
        &results->aggregate
    );

release_value:
    results->release_value_count =
        nc_test_shared_release((NcRawSharedOwner){ { value.view.object, &value.view.vtable->unknown } });

release_calculator:
    results->release_query_count =
        nc_test_shared_release((NcRawSharedOwner){ calculator_unknown });
    return status;
}

/* Consumes one strong owner and checks the weak protocol from plain C. */
int nc_c_exercise_weak(NcRawSharedOwner owned, const NcInterfaceId *requested) {
    NcSharedWeakRaw weak = { owned.view.object }, copy = {0};
    NcRawSharedBorrow borrow = { owned.view };
    NcRawSharedBorrow half = { { owned.view.object, NULL } };
    if (nc_test_shared_downgrade(half, &weak) != NC_E_POINTER || weak.control) return 0;
    if (nc_test_shared_downgrade(borrow, NULL) != NC_E_POINTER ||
        nc_test_weak_clone(weak, &copy) != NC_E_POINTER || copy.control) return 0;
    if (nc_test_shared_retain(half) || nc_test_shared_release((NcRawSharedOwner){ half.view }))
        return 0;
    const IUnknownVTable *table = owned.view.vtable;
    if (nc_test_shared_select(half, requested, &table) != NC_E_POINTER || table) return 0;
    nc_test_weak_release(weak);
    if (nc_test_shared_downgrade(borrow, &weak) != NC_OK) return 0;
    if ((void *)weak.control != owned.view.object) return 0;
    if (nc_test_weak_clone(weak, &copy) != NC_OK || copy.control != weak.control) return 0;
    NcInterfaceId stale = *requested;
    stale.abi_signature.digest = NULL;
    NcRawSharedOwner promoted = owned;
    if (nc_test_weak_upgrade(weak, requested, NULL) != NC_E_POINTER ||
        nc_test_weak_upgrade((NcSharedWeakRaw){0}, requested, &promoted) != NC_E_POINTER ||
        promoted.view.object || promoted.view.vtable) return 0;
    promoted = owned;
    if (nc_test_weak_upgrade(weak, NULL, &promoted) != NC_E_POINTER ||
        promoted.view.object || promoted.view.vtable) return 0;
    promoted = owned;
    if (nc_test_weak_upgrade(weak, &stale, &promoted) != NC_E_ABI_VERSION ||
        promoted.view.object || promoted.view.vtable) return 0;
    if (nc_test_weak_upgrade(weak, requested, &promoted) != NC_OK) return 0;
    if (promoted.view.object != owned.view.object || !exact_identity(promoted.view.vtable, requested)) return 0;
    if (nc_test_shared_release(promoted) != 1 || nc_test_shared_release(owned) != 0) return 0;
    /* A failure must clear even a nonempty output. */
    promoted = owned;
    NcStatus status = nc_test_weak_upgrade(weak, &stale, &promoted);
    int result = status == NC_E_DROPPED && !promoted.view.object && !promoted.view.vtable;
    nc_test_weak_release(copy);
    nc_test_weak_release(weak);
    return result;
}

/* Independent wire declaration: native Rust enum size/layout is never observed. */
typedef struct {
    int64_t tag; /* Zero-based declaration ordinals occupy the common raw tag. */
    union {
        struct { uint8_t enabled; } flag; /* Valid bool bytes are exactly 0 and 1. */
        struct { uint8_t empty; } empty; /* Ignored for the unit alternative. */
    } payload;
} NativeChoiceWire;

/* Both copied result projections use this out slot and decode only on success. */
NcStatus nc_c_copied_choice(void *object, uint32_t mode, NativeChoiceWire *out) {
    (void)object;
    if (mode == 2) return -14; /* NC_E_DROPPED, without touching output. */
    NativeChoiceWire value = {0};
    value.tag = mode == 1 ? INT64_MAX : 0;
    value.payload.flag.enabled = 1;
    *out = value;
    return 0;
}

/* Real generated Rust thunk, using the same C calling convention as plugin slots. */
typedef int32_t (*NativeChoiceEcho)(void *, NativeChoiceWire, NativeChoiceWire *);

/* Malformed data stays in unrestricted C storage until the thunk rejects it. */
int32_t nc_c_exercise_choice(void *object, NativeChoiceEcho echo, int32_t invalid_tag, int32_t invalid_bool) {
    NativeChoiceWire input = {0}, output = {0};
    input.tag = 1;
    input.payload.empty.empty = 255; /* Inactive bytes must not be validated/read. */
    if (echo(object, input, &output) != 0 || output.tag != 1) return 0;
    input.tag = 0;
    for (uint8_t enabled = 0; enabled < 2; ++enabled) {
        input.payload.flag.enabled = enabled;
        if (echo(object, input, &output) != 0 || output.tag != 0 ||
            output.payload.flag.enabled != enabled) return 0;
    }
    input.payload.flag.enabled = 2;
    if (echo(object, input, &output) != invalid_bool) return 0;
    input.tag = 999;
    if (echo(object, input, &output) != invalid_tag) return 0;
    return 1;
}

/* Generic output uses four arguments, plus the ordinary required-total return. */
typedef NcStatus (*NativeChoiceOutput)(void *, uint64_t, uint64_t,
    NativeChoiceWire *, uint64_t *, uint32_t *);

/* These initialized C bytes are intentionally invalid as native Rust bool/enums.
 * The new thunk must only write them, then publish the explicit initialized prefix. */
int32_t nc_c_exercise_choice_output(void *object, NativeChoiceOutput output) {
    NativeChoiceWire slots[3];
    memset(slots, 0x55, sizeof(slots));
    NativeChoiceWire tail = slots[2];
    uint64_t written = UINT64_MAX;
    uint32_t required = UINT32_MAX;
    if (output(object, 0, 3, slots, &written, &required) != 0 ||
        required != 2 || written != 2 || slots[0].tag != 0 ||
        slots[0].payload.flag.enabled != 1 || slots[1].tag != 1 ||
        memcmp(&slots[2], &tail, sizeof(tail)) != 0) return 0;
    /* Zero capacity is a valid query; required total is not its written count. */
    if (output(object, 0, 0, NULL, &written, &required) != 0 ||
        written != 0 || required != 2) return 0;
    return 1;
}

extern NcStatus nc_test_validate_host(const NcHostApi *host);

/* Use C's independently declared layouts to call the generated acquisition adapter. */
int32_t nc_c_exercise_host_bootstrap(const NcHostApi *host, const NcPluginDescriptor *plugin,
                                    NcStatus expected, NcStatus incompatible) {
    if (!host || host->size != sizeof(*host) || host->abi_magic != NC_COM_ABI_MAGIC ||
        host->abi_version != NC_COM_ABI_VERSION || !host->runtime || !host->debug || !host->persistence) return 0;
    if (!plugin || plugin->abi_magic != NC_COM_ABI_MAGIC ||
        plugin->abi_version != NC_COM_ABI_VERSION || !plugin->acquire) return 0;

    NcFactoryResult result = plugin->acquire(host);
    if (result.status != expected || host->runtime->plugin_count() != 1)
        return 0;
    result = plugin->acquire(host);
    if (result.status != 0 || !result.payload.owner.view.object || !result.payload.owner.view.vtable)
        return 0;
    NcRawSharedOwner owner = result.payload.owner;
    if (nc_test_shared_release(owner) != 0) return 0;

    /* The reader must reject an unmarked record using only size and marker. */
    const struct { size_t size; uint32_t marker; } unmarked_host = {
        sizeof(NcHostApi), NC_COM_ABI_VERSION
    };
    if (nc_test_validate_host((const NcHostApi *)&unmarked_host) != incompatible) return 0;
    /* A recognized header can still carry an unsupported ABI version. */
    const struct { size_t size; uint32_t marker, version; } unsupported_host = {
        sizeof(NcHostApi), NC_COM_ABI_MAGIC, NC_COM_ABI_VERSION + 1
    };
    return nc_test_validate_host((const NcHostApi *)&unsupported_host) == incompatible;
}

/* Calls the fixture's registration, loading, lookup and acquisition slots. */
int32_t nc_c_exercise_registration(const NcPluginApi *api, const NcPluginDescriptor *plugin, NcStatus range_error) {
    static const uint8_t path[] = "fixture";
    NcPluginInfo linked, dynamic, found;
    if (api->register_plugin_descriptor(plugin, &linked) != 0 ||
        api->load_plugin_library_utf8(path, sizeof(path) - 1, &dynamic) != 0 ||
        api->plugin_info(linked.plugin_id, &found) != 0) return 0;
    if (linked.registration != 0 || dynamic.registration != linked.registration ||
        found.registration != linked.registration) return 0;
    NcBoundFactory binding;
    if (api->bind_factory_plugin(found.registration, found.factory.interface, &binding) != 0) return 0;
    NcFactoryResult result = binding.acquire(binding.context);
    if (result.status != 0 || !result.payload.owner.view.object || !result.payload.owner.view.vtable) return 0;
    NcRawSharedOwner owner = result.payload.owner;
    if (nc_test_shared_release(owner) != 0) return 0;
    return api->bind_factory_plugin(SIZE_MAX, found.factory.interface, &binding) == range_error;
}

/* Exact completed serializer projection, independently declared in C. */
typedef struct NcSerializationOutputVTable {
    IUnknownVTable unknown;
    NcStatus (*byte_len)(void *, uint64_t *);
    NcStatus (*copy_to)(void *, uint64_t, uint64_t, uint8_t *, uint64_t *, uint64_t *);
} NcSerializationOutputVTable;

/* Canonical schema and UUIDv5 for example.Gain with one U16 field. */
int32_t nc_c_matches_persisted_gain(const NcObjectUnknownVTable *table) {
    static const uint8_t schema[] =
        "neocogi.persisted-stream.v1\0"
        "\x00\x00\x00\x01"
        "\x08\x63\x3b\xb3\x43\x8a\x55\x1f\x88\xe6\x1c\x12\x25\x34\xb1\x2c"
        "\x01\x00\x00\x00\x01"
        "\x00\x00\x00\x04" "gain" "\x11\x06";
    static const NcGuid saved = {
        UINT32_C(0xa349b056), UINT16_C(0x6571), UINT16_C(0x58ba), { 0xbd, 0xb2, 0x4e, 0x15, 0x61, 0x42, 0xb3, 0x3e }
    };
    return table && table->schema_len == sizeof(schema) - 1 &&
        memcmp(table->schema, schema, sizeof(schema) - 1) == 0 &&
        memcmp(&table->type_id, &saved, sizeof(saved)) == 0;
}

/* Only this fixture owns these callback controls. The C entry calls the host
   synchronously and resets them before returning. */
static NcReadArc read_node;
static unsigned read_mode;
static NcRawSharedOwner wrong_node;
static NcRawSharedOwner repeated_node;
static const IUnknownVTable *wrong_iid_view;
static const IUnknownVTable *stale_digest_view;
static unsigned constructor_calls;
static unsigned repeated_reads;

static NcStatus read_test_node(NcRawInterface reader, NcRawSharedOwner *out) {
    ++constructor_calls;
    switch (read_mode) {
    case 1:
        *out = (NcRawSharedOwner){0};
        return NC_OK;
    case 2:
        *out = (NcRawSharedOwner){ { reader.object, NULL } };
        return NC_OK;
    case 3:
        /* A negative result leaves any scratch value inactive. */
        *out = (NcRawSharedOwner){ { reader.object, reader.vtable } };
        return NC_E_CLOSED;
    case 4:
    case 6:
    case 7:
        nc_test_shared_retain((NcRawSharedBorrow){ wrong_node.view });
        *out = wrong_node;
        if (read_mode == 6) out->view.vtable = wrong_iid_view;
        if (read_mode == 7) out->view.vtable = stale_digest_view;
        return NC_OK;
    case 5: {
        NcRawSharedOwner decoded = {0};
        NcStatus status = read_node(reader, &decoded);
        if (status != NC_OK) return status;
        if (repeated_node.view.object) {
            nc_test_shared_release(decoded);
            decoded = repeated_node;
        } else {
            repeated_node = decoded;
        }
        nc_test_shared_retain((NcRawSharedBorrow){decoded.view});
        *out = decoded;
        ++repeated_reads;
        return NC_OK;
    }
    default:
        return read_node(reader, out);
    }
}

/* The first row reads today's node shape. The second reads a historical
   Gain record into a node. The host must reject a bad second row atomically. */
NcStatus nc_c_migrate_gain(const NcHostApi *host, const NcObjectTypeInfo *info,
    const NcObjectUnknownVTable *old, NcReadArc read, NcReadArc migrate,
    NcRawSharedBorrow format, const uint8_t *document, size_t length, NcRawSharedOwner *output) {
    const NcPersistenceApi *api = host->persistence;
    NcPersistenceContext *context = NULL;
    NcStatus outcome = NC_E_INVALID_ARG;
    const NcPersistenceLimits limits = { 1024, 32, 16, 128, 8, 8, 8, 32, 32, 1024 };
    const NcRawSharedBorrow absent = {0};
    NcArcReadEntry rows[] = {
        { info, {0}, NULL, 0, read },
        { info, old->type_id, old->schema, old->schema_len, migrate }
    };
    const NcPersistenceConstructors provider = { sizeof(provider), old->type_id, rows, 2, NULL, 0 };
    if (api->create_context(&context) != NC_OK || !context) goto done;
    if (api->register_arc(context, NULL) != NC_E_POINTER || api->register_box(context, NULL) != NC_E_POINTER)
        goto done;
    rows[1].input_schema_len = 0;
    if (api->import_static(context, &provider) != NC_E_INVALID_ARG) goto done;
    rows[1].input_schema_len = old->schema_len;
    if (api->import_static(context, &provider) != NC_OK) goto done;
    outcome = api->restore_arc(context, format, absent, document, length, limits, output);
done:
    if (context) api->destroy_context(context);
    return outcome;
}

/* Registers a C callback, uses one explicit codec and returns one new owner. */
NcStatus nc_c_exercise_persistence(const NcHostApi *host, const NcObjectTypeInfo *info,
    NcReadArc read, NcRawSharedBorrow format, NcRawSharedOwner root, NcRawSharedOwner wrong,
    NcRawSharedOwner *output) {
    NcPersistenceContext *context = NULL;
    NcRawSharedOwner restored = {0};
    NcRawInterface output_owner = {0};
    NcStatus outcome = NC_E_INVALID_ARG;
    const NcPersistenceApi *api = host->persistence;
    const NcRawSharedBorrow absent = {0};
    const NcGuid current = {0};
    static const uint8_t stale_digest[32] = {0};
    const NcInterfaceId wrong_identity = { current, wrong.view.vtable->interface_id->abi_signature };
    const NcInterfaceId stale_identity = { wrong.view.vtable->interface_id->iid, { &stale_digest } };
    const IUnknownVTable wrong_iid = { &wrong_identity };
    const IUnknownVTable wrong_digest = { &stale_identity };
    const NcPersistenceLimits limits = { 1024, 32, 16, 128, 8, 8, 8, 32, 32, 1024 };
    const NcArcReadEntry row = { info, current, NULL, 0, read_test_node };
    if (api->size != sizeof(*api) || api->create_context(&context) != NC_OK || !context)
        goto done;

    read_node = read;
    wrong_node = wrong;
    wrong_iid_view = &wrong_iid;
    stale_digest_view = &wrong_digest;
    if (api->register_arc(context, &row) != NC_OK) goto done;
    uint8_t document[1024] = {0};
    uint64_t length = 0, written = 0, copied = 0;
    const NcRawSharedBorrow root_borrow = {root.view};
    const NcRawInterface sentinel = { document, root.view.vtable };
    NcRawInterface rejected_output = sentinel;
    NcPersistenceLimits too_small = limits;
    too_small.objects = 0;
    if (api->save_arc(context, format, root_borrow, too_small, &rejected_output) != NC_E_OUT_OF_RANGE ||
        rejected_output.object != sentinel.object || rejected_output.vtable != sentinel.vtable) goto done;
    if (api->save_arc(context, format, root_borrow, limits, &output_owner) != NC_OK ||
        !output_owner.object || !output_owner.vtable) goto done;
    /* Output custody survives ending the original registry's lifetime. */
    api->destroy_context(context);
    context = NULL;
    const NcSerializationOutputVTable *output_table = (const NcSerializationOutputVTable *)output_owner.vtable;
    if (output_table->byte_len(output_owner.object, &length) != NC_OK || length < 2 || length > sizeof(document)) goto done;
    if (output_table->copy_to(output_owner.object, 0, 1, document, &written, &copied) != NC_E_OUT_OF_RANGE ||
        written != 0 || copied != 0) goto done;
    if (output_table->copy_to(output_owner.object, 0, sizeof(document), document, &written, &copied) != NC_OK ||
        written != length || copied != length) goto done;
    if (api->create_context(&context) != NC_OK || !context ||
        api->register_arc(context, &row) != NC_OK) goto done;

    /* A malformed document, context or callback result cannot publish an owner. */
    NcRawSharedOwner rejected = { { document, root.view.vtable } };
    const NcRawSharedBorrow half_context = { { root.view.object, NULL } };
    if (api->restore_arc(context, format, absent, document, 1, limits, &rejected) == NC_OK ||
        api->restore_arc(context, format, half_context, document, (size_t)length, limits, &rejected) != NC_E_POINTER ||
        rejected.view.object != document || rejected.view.vtable != root.view.vtable || constructor_calls != 0) goto done;
    const NcStatus failures[] = {
        NC_E_POINTER, NC_E_POINTER, NC_E_CLOSED, NC_E_INVALID_ARG, NC_E_INVALID_ARG, NC_E_NOINTERFACE, NC_E_ABI_VERSION
    };
    for (read_mode = 1; read_mode <= sizeof(failures) / sizeof(*failures); ++read_mode) {
        unsigned calls = constructor_calls;
        if (api->restore_arc(context, format, absent, document, (size_t)length, limits, &rejected) != failures[read_mode - 1] ||
            rejected.view.object != document || rejected.view.vtable != root.view.vtable) goto done;
        if (constructor_calls - calls != (read_mode == 5 ? 2u : 1u)) goto done;
        if (read_mode == 4 || read_mode == 6 || read_mode == 7) {
            uint32_t retained = nc_test_shared_retain((NcRawSharedBorrow){wrong.view});
            if (nc_test_shared_release(wrong) != 1 || retained != 2) goto done;
        }
    }
    if (repeated_reads != 2 || !repeated_node.view.object || !repeated_node.view.vtable) goto done;
    uint32_t remaining = nc_test_shared_release(repeated_node);
    repeated_node = (NcRawSharedOwner){0};
    if (remaining != 0) goto done;
    read_mode = 0;
    if (api->restore_arc(context, format, absent, document, (size_t)length, limits, &restored) != NC_OK) goto done;
    *output = restored;
    restored = (NcRawSharedOwner){0};
    outcome = NC_OK;
done:
    read_mode = 0;
    constructor_calls = 0;
    repeated_reads = 0;
    read_node = NULL;
    wrong_node = (NcRawSharedOwner){0};
    wrong_iid_view = NULL;
    stale_digest_view = NULL;
    if (output_owner.object) {
        const NcObjectTypeInfo *output_info = ((NcBoxedLifetimeState *)output_owner.object)->type_info;
        output_info->destroy_value(output_owner.object);
        output_info->deallocate(output_owner.object);
    }
    nc_test_shared_release(restored);
    nc_test_shared_release(root);
    nc_test_shared_release(wrong);
    nc_test_shared_release(repeated_node);
    repeated_node = (NcRawSharedOwner){0};
    if (context) api->destroy_context(context);
    return outcome;
}

/* The C implementation publishes a fresh common-header allocation per result. */
static unsigned factory_released;
static unsigned factory_freed;
static NcInterfaceId factory_contract;
static uint8_t factory_digest[32];
static NcStatus factory_status;
static void *factory_current;
static int matches_factory(const NcInterfaceId *expected) {
    return memcmp(&expected->iid, &factory_contract.iid, sizeof(NcGuid)) == 0 &&
        expected->abi_signature.digest &&
        memcmp(*expected->abi_signature.digest, *factory_contract.abi_signature.digest, 32) == 0;
}
static void destroy_factory(void *object) {
    if (object != factory_current) abort();
    ++factory_released;
}
static void deallocate_factory(void *object) {
    factory_current = NULL;
    ++factory_freed;
    free(object);
}
static const IUnknownVTable FACTORY_TABLE = { &factory_contract };
static const IUnknownVTable FACTORY_WITHOUT_ID = { NULL };
static const uint8_t ROOT_DIGEST[32] = NC_IUNKNOWN_ABI_DIGEST_INIT;
static const NcInterfaceId ROOT_ID = { NC_IUNKNOWN_IID_INIT, { &ROOT_DIGEST } };
static const NcObjectUnknownVTable ROOT_TABLE = {
    { &ROOT_ID }, { UINT32_C(0xfc6f9560), UINT16_C(0xb419), UINT16_C(0x50ad), { 0x81, 0x24, 0xb0, 0x4a, 0xb0, 0xad, 0x48, 0x0f } },
    NULL, 0
};
static const IUnknownVTable *const FACTORY_TABLES[] = { &ROOT_TABLE.unknown };
static const NcObjectTypeInfo FACTORY_INFO = { destroy_factory, deallocate_factory, FACTORY_TABLES, 1 };

void nc_c_prepare_native_factory(const NcInterfaceId *identity, NcStatus status) {
    if (factory_current) abort();
    memcpy(factory_digest, *identity->abi_signature.digest, sizeof(factory_digest));
    factory_contract = (NcInterfaceId){ identity->iid, { (const uint8_t (*)[32])&factory_digest } };
    factory_status = status;
    factory_released = 0;
    factory_freed = 0;
}

unsigned nc_c_factory_releases(void) { return factory_released; }
unsigned nc_c_factory_frees(void) { return factory_freed; }

NcRawSharedBorrow nc_c_factory_borrow(void) { return (NcRawSharedBorrow){ { factory_current, &FACTORY_TABLE } }; }
const IUnknownVTable *nc_c_factory_iunknown_vtable(void) { return &ROOT_TABLE.unknown; }

/* A negative result must never inspect either word of the inactive owner. */
static NcFactoryResult native_factory_failure(NcStatus status) {
    NcFactoryResult result = { .status = status };
    memset(result.payload.inactive, 0xff, sizeof(result.payload.inactive));
    return result;
}

static NcFactoryResult native_factory_result(const IUnknownVTable *table, int present) {
    NcFactoryResult result = { .status = 1, .payload.owner = { { NULL, table } } };
    if (present) {
        if (factory_current) abort();
        NcSharedLayout layout;
        if (nc_test_shared_layout(0, 1, &layout) != NC_OK) abort();
        factory_current = malloc(layout.size);
        if (!factory_current) return native_factory_failure(NC_E_OUT_OF_MEMORY);
        if (nc_test_shared_init(factory_current, &FACTORY_INFO) != NC_OK) abort();
        result.payload.owner.view.object = factory_current;
    }
    return result;
}

NcFactoryResult nc_c_native_bootstrap(const NcHostApi *host) {
    (void)host; /* The issuing binding supplies a valid host. */
    if (factory_status < 0) return native_factory_failure(factory_status);
    return native_factory_result(&FACTORY_TABLE, 1);
}

NcFactoryResult nc_c_native_acquire(NcPluginRegistration registration, NcInterfaceId expected) {
    if (registration > 2) return native_factory_failure(NC_E_OUT_OF_RANGE);
    if (!matches_factory(&expected))
        return native_factory_failure(NC_E_ABI_VERSION);
    return native_factory_result(registration == 2 ? &FACTORY_WITHOUT_ID : &FACTORY_TABLE, registration != 1);
}

/* Independent boxed storage and cleanup. The boxed prefix contains one word. */
typedef struct NcBoxedCAllocation {
    NcBoxedLifetimeState lifetime;
    NcLifecycleCounters *counters;
} NcBoxedCAllocation;
_Static_assert(offsetof(NcObjectUnknownVTable, unknown) == 0, "class table IUnknown prefix");
_Static_assert(offsetof(NcObjectUnknownVTable, type_id) == sizeof(void *), "class GUID offset");
_Static_assert(sizeof(NcObjectUnknownVTable) == 3 * sizeof(void *) + sizeof(NcGuid), "owned class table size");
_Static_assert(sizeof(NcObjectTypeInfo) == 4 * sizeof(void *), "object type information size");
_Static_assert(offsetof(NcObjectTypeInfo, destroy_value) == 0, "object cleanup callback offset");
_Static_assert(offsetof(NcObjectTypeInfo, deallocate) == sizeof(void *), "object deallocate callback offset");
_Static_assert(offsetof(NcObjectTypeInfo, interfaces) == 2 * sizeof(void *), "object interface tables offset");
_Static_assert(offsetof(NcObjectTypeInfo, interface_count) == 3 * sizeof(void *), "object interface count offset");
_Static_assert(sizeof(NcBoxedLifetimeState) == sizeof(void *), "boxed lifetime size");
_Static_assert(offsetof(NcBoxedLifetimeState, type_info) == 0, "boxed metadata prefix");

static void nc_c_boxed_destroy(void *object) {
    ((NcBoxedCAllocation *)object)->counters->destroyed += 1;
}
static void nc_c_boxed_free(void *object) {
    NcBoxedCAllocation *storage = object;
    storage->counters->freed += 1;
    free(storage);
}

static const NcObjectUnknownVTable BOXED_ROOT_TABLE = {
    { &ROOT_ID }, { UINT32_C(0x9d834d8f), UINT16_C(0xc817), UINT16_C(0x58c7), { 0x93, 0x11, 0xc9, 0x8b, 0xf1, 0xa1, 0x99, 0x35 } },
    NULL, 0
};
static const IUnknownVTable *const BOXED_TABLES[] = { &BOXED_ROOT_TABLE.unknown };
static const NcObjectTypeInfo BOXED_INFO = { nc_c_boxed_destroy, nc_c_boxed_free, BOXED_TABLES, 1 };

NcRawInterface nc_c_new_boxed(NcLifecycleCounters *counters) {
    NcBoxedCAllocation *boxed = malloc(sizeof(*boxed));
    if (!boxed) return (NcRawInterface){0};
    *boxed = (NcBoxedCAllocation){ { &BOXED_INFO }, counters };
    return (NcRawInterface){ boxed, &BOXED_ROOT_TABLE.unknown };
}

/* Boxed disposal uses the sole-owner slot and the header's matched callbacks. */
static void nc_c_dispose_boxed(IUnknown owner) {
    if (!owner.object || !owner.vtable) return;
    const NcObjectTypeInfo *info = ((const NcBoxedLifetimeState *)owner.object)->type_info;
    void (*destroy)(void *) = info->destroy_value;
    void (*deallocate)(void *) = info->deallocate;
    destroy(owner.object);
    deallocate(owner.object);
}

int nc_c_exercise_split_lifetimes(const NcInterfaceId *rust_root, size_t rust_size, size_t rust_align) {
    NcSharedLayout layout = {0};
    if (nc_test_shared_layout(0, 1, &layout) != NC_OK ||
        layout.size != rust_size || layout.align != rust_align || layout.payload_offset != rust_size ||
        layout.size != 3 * sizeof(void *)) return 0;
    if (nc_test_shared_layout(1, 3, &layout) != NC_E_INVALID_ARG ||
        layout.size || layout.align || layout.payload_offset) return 0;
    if (nc_test_shared_layout((size_t)PTRDIFF_MAX, 1, &layout) != NC_E_OUT_OF_RANGE ||
        layout.size || layout.align || layout.payload_offset) return 0;
    if (nc_test_shared_layout(0, 1, NULL) != NC_E_POINTER || nc_test_shared_init(NULL, NULL) != NC_E_POINTER)
        return 0;

    NcLifecycleCounters shared_counts = {0}, boxed_counts = {0};
    NcRawSharedOwner shared = nc_c_new_shared(&shared_counts);
    if (!shared.view.object || !exact_identity(shared.view.vtable, rust_root)) return 0;
    if (!nc_c_exercise_weak(shared, rust_root)) return 0;

    NcRawInterface boxed = nc_c_new_boxed(&boxed_counts);
    if (!boxed.object || !exact_identity(boxed.vtable, rust_root)) return 0;
    nc_c_dispose_boxed(boxed);
    return shared_counts.freed == 1 && boxed_counts.freed == 1 &&
        shared_counts.destroyed == 1 && boxed_counts.destroyed == 1;
}

/* Optional owning and borrowed cases use the declared tag and active union. */
typedef struct NativeOptionalValueBorrow {
    int64_t tag;
    union { uint8_t none; INativeValueAbi some; } payload;
} NativeOptionalValueBorrow;
typedef struct NativeOptionalValueOwner {
    int64_t tag;
    union {
        uint8_t none;
        NativeValueOwner some;
    } payload;
} NativeOptionalValueOwner;
typedef void (*NativeValueCallback)(void *context, NativeOptionalValueBorrow borrow);
typedef struct NativeLoan {
    int64_t tag;
    union { uint8_t missing; INativeValueAbi view; int32_t number; } payload;
} NativeLoan;
typedef struct NativeResultLoan {
    int64_t tag;
    union { INativeValueAbi ok; int32_t err; } payload;
} NativeResultLoan;
typedef void (*NativeResultLoanCallback)(void *, NativeResultLoan);
typedef struct NativeCapability NativeCapability;
typedef struct NativeBoxedActionsTable NativeBoxedActionsTable;
typedef struct NativeBoxedActions {
    void *object;
    const NativeBoxedActionsTable *vtable;
} NativeBoxedActions;
typedef struct NativeOptionalBoxedBorrow {
    int64_t tag;
    union { uint8_t none; NativeBoxedActions some; } payload;
} NativeOptionalBoxedBorrow;
typedef void (*NativeBoxedCallback)(void *context, NativeOptionalBoxedBorrow borrow);
typedef struct NativeAccess {
    int64_t tag;
    union { INativeValueAbi read; NativeBoxedActions edit; NativeValueOwner own; } payload;
} NativeAccess;
struct NativeBoxedActionsTable {
    IUnknownVTable unknown;
    NcStatus (*find)(void *, NativeOptionalValueOwner *);
    NcStatus (*invalidate)(void *);
    NcStatus (*child)(void *, NativeBoxedActions *);
    NcStatus (*child_mut)(void *, NativeBoxedActions *);
    NcStatus (*visit_child)(void *, void *, NativeBoxedCallback);
    NcStatus (*replace_child)(void *, NativeBoxedActions, uint32_t);
    NcStatus (*access)(void *, uint32_t, NativeAccess *);
};
typedef struct NativeCapabilityTable {
    IUnknownVTable unknown;
    NcStatus (*find)(void *, uint32_t, NativeOptionalValueOwner *);
    NcStatus (*load)(void *, uint32_t, NativeOptionalValueOwner *);
    NcStatus (*observed)(void *, uint32_t, void *, NativeValueCallback);
    NcStatus (*read)(void *, NativeOptionalValueBorrow, int32_t *);
    NcStatus (*invalidate)(void *);
    NcStatus (*invalidate_borrowed)(void *, NativeBoxedActions);
    NcStatus (*stable)(void *, uint32_t, NativeOptionalValueBorrow *);
    NcStatus (*direct_loan)(void *, uint32_t, NativeOptionalValueBorrow *);
    NcStatus (*read_loan)(void *, NativeLoan, int32_t *);
    NcStatus (*find_loan)(void *, uint32_t, NativeLoan *);
    NcStatus (*visit_loan)(void *, uint32_t, void *, NativeResultLoanCallback);
} NativeCapabilityTable;
struct NativeCapability {
    void *object;
    const NativeCapabilityTable *vtable;
};

/* Check the object and table offsets for both borrow and owner records. */
int nc_c_matches_callable_slot_layout(size_t size, size_t alignment, size_t object_offset, size_t table_offset) {
#define MATCH_PAIR_LAYOUT(Type) \
    (size == sizeof(Type) && alignment == _Alignof(Type) && \
     object_offset == offsetof(Type, object) && table_offset == offsetof(Type, vtable))
    return MATCH_PAIR_LAYOUT(INativeValueAbi) &&
        MATCH_PAIR_LAYOUT(NativeBoxedActions) &&
        size == sizeof(NativeValueOwner) && alignment == _Alignof(NativeValueOwner) &&
        object_offset == offsetof(NativeValueOwner, view.object) &&
        table_offset == offsetof(NativeValueOwner, view.vtable);
#undef MATCH_PAIR_LAYOUT
}

/* The Rust slot agrees on the independently declared result geometry. */
int nc_c_matches_tagged_owner_layout(size_t size, size_t alignment) {
    return size == sizeof(NativeOptionalValueOwner) && alignment == _Alignof(NativeOptionalValueOwner);
}

/* The Rust harness supplies a portable thread-local address probe. */
typedef const void *(*NativeThreadProbe)(void);
typedef struct NativeCallbackState {
    NativeThreadProbe thread;
    const void *initiating_thread;
    unsigned calls;
    int32_t value;
} NativeCallbackState;

static int record_native_callback(NativeCallbackState *state) {
    if (state->thread() != state->initiating_thread) return 0;
    state->calls++;
    return 1;
}

/* The active tag selects a live borrow or absence. */
static void on_native_value(void *context, NativeOptionalValueBorrow borrow) {
    NativeCallbackState *state = context;
    if (!record_native_callback(state)) return;
    if (borrow.tag == 0) {
        state->value = -1;
    } else if (borrow.tag != 1 || borrow.payload.some.vtable->value(borrow.payload.some.object, &state->value) != NC_OK) {
        state->value = -2;
    }
}

/* Both Result alternatives are data delivered on successful dispatch. */
static void on_result_loan(void *context, NativeResultLoan loan) {
    NativeCallbackState *state = context;
    if (!record_native_callback(state)) return;
    if (loan.tag == 1) {
        state->value = loan.payload.err;
    } else if (loan.tag != 0 || loan.payload.ok.vtable->value(loan.payload.ok.object, &state->value) != NC_OK) {
        state->value = -2;
    }
}

/* Use the exclusive result only inside the callback. The pair owns nothing. */
static void on_native_boxed_actions(void *context, NativeOptionalBoxedBorrow borrow) {
    NativeCallbackState *state = context;
    if (!record_native_callback(state)) return;
    state->value = borrow.tag == 0 ? -1 : borrow.tag == 1 ? borrow.payload.some.vtable->invalidate(borrow.payload.some.object) : NC_E_INVALID_TAG;
}

int32_t nc_c_exercise_callable_slots(NativeCapability receiver, NativeThreadProbe thread) {
    const NativeCapabilityTable *table = receiver.vtable;
    void *object = receiver.object;
    NativeOptionalValueOwner output = {0};
    NativeOptionalValueBorrow absent = {0};
    NativeCallbackState callback_state = {thread, thread(), 0, 0};
    int32_t value;
    if (table->load(object, 0, &output) != NC_OK || output.tag != 1 || !output.payload.some.view.object || !output.payload.some.view.vtable) return 1;
    /* The sentinel pair owns no credit of its own. */
    NativeOptionalValueOwner other = output;
    if (table->find(object, 1, &other) != NC_OK || other.tag != 0) return 2;
    other = output;
    if (table->load(object, 2, &other) != NC_E_DROPPED ||
        other.tag != 1 || other.payload.some.view.object != output.payload.some.view.object || other.payload.some.view.vtable != output.payload.some.view.vtable) return 3;
    if (table->read(object, (NativeOptionalValueBorrow){.tag = 99}, &value) != NC_E_INVALID_TAG) return 18;
    if (table->read(object, (NativeOptionalValueBorrow){1, {.some = {NULL, NULL}}}, &value) != NC_E_POINTER) return 19;
    if (table->read(object, absent, &value) != NC_OK || value != -1) return 4;
    if (table->read(object, (NativeOptionalValueBorrow){1, {.some = output.payload.some.view}}, &value) != NC_OK || value != 42) return 6;
    if (table->observed(object, 0, &callback_state, on_native_value) != NC_OK ||
        callback_state.calls != 1 || callback_state.value != 42) return 7;
    if (table->observed(object, 1, &callback_state, on_native_value) != NC_OK ||
        callback_state.calls != 2 || callback_state.value != -1) return 8;
    if (table->observed(object, 2, &callback_state, on_native_value) != NC_E_DROPPED || callback_state.calls != 2) return 9;
    if (table->invalidate(object) != NC_OK) return 11;
    INativeValueAbi owned = output.payload.some.view;
    if (owned.vtable->value(owned.object, &value) != NC_OK || value != 42) return 12;
    NativeOptionalValueBorrow borrow = {0};
    if (table->stable(object, 0, &borrow) != NC_OK ||
        borrow.tag != 1 || borrow.payload.some.object != owned.object || borrow.payload.some.vtable != owned.vtable) return 13;
    /* The source remains live after the slot returns. This pair owns nothing. */
    if (borrow.payload.some.vtable->value(borrow.payload.some.object, &value) != NC_OK || value != 42) return 14;
    NativeOptionalValueBorrow other_borrow = borrow;
    if (table->stable(object, 2, &other_borrow) != NC_E_DROPPED ||
        other_borrow.tag != 1 || other_borrow.payload.some.object != borrow.payload.some.object || other_borrow.payload.some.vtable != borrow.payload.some.vtable) return 15;
    if (table->stable(object, 1, &other_borrow) != NC_OK || other_borrow.tag != 0) return 16;
    NativeLoan loan;
    if (table->find_loan(object, 0, &loan) != NC_OK || loan.tag != 1 ||
        loan.payload.view.object != owned.object || loan.payload.view.vtable != owned.vtable) return 20;
    if (table->read_loan(object, loan, &value) != NC_OK || value != 42) return 21;
    if (table->find_loan(object, 1, &loan) != NC_OK || loan.tag != 2 || loan.payload.number != 17) return 22;
    if (table->read_loan(object, loan, &value) != NC_OK || value != 17) return 23;
    if (table->read_loan(object, (NativeLoan){.tag = -1}, &value) != NC_E_INVALID_TAG) return 24;
    if (table->visit_loan(object, 0, &callback_state, on_result_loan) != NC_OK ||
        callback_state.calls != 3 || callback_state.value != 42) return 25;
    if (table->visit_loan(object, 1, &callback_state, on_result_loan) != NC_OK ||
        callback_state.calls != 4 || callback_state.value != 17) return 26;
    if (table->visit_loan(object, 2, &callback_state, on_result_loan) != NC_E_DROPPED ||
        callback_state.calls != 4) return 27;
    if (nc_test_shared_release((NcRawSharedOwner){ { owned.object, &owned.vtable->unknown } }) != 1) return 17;
    return 0;
}

/* Exercise independent C dispatch through two receiver-bound out pairs and a
 * tagged callback slot. Each exclusive borrow ends before the next root call. */
int32_t nc_c_exercise_boxed_borrow_slots(NativeCapability receiver, NativeBoxedActions root,
                                     NativeThreadProbe thread) {
    const NativeBoxedActionsTable *table = root.vtable;
    NativeBoxedActions read = {0};
    NativeOptionalValueOwner value = {0};
    if (table->child(root.object, &read) != NC_OK || !read.object || !read.vtable) return 1;
    if (read.vtable->find(read.object, &value) != NC_OK || value.tag != 1 || !value.payload.some.view.object || !value.payload.some.view.vtable) return 2;
    int32_t number;
    INativeValueAbi owned = value.payload.some.view;
    NcStatus status = owned.vtable->value(owned.object, &number);
    nc_test_shared_release((NcRawSharedOwner){ { owned.object, &owned.vtable->unknown } });
    if (status != NC_OK || number != 42) return 3;

    NativeBoxedActions edit = {0};
    if (table->child_mut(root.object, &edit) != NC_OK || !edit.object || !edit.vtable) return 4;
    /* The shared child borrow has ended. Transfer this reborrow for the call. */
    if (receiver.vtable->invalidate_borrowed(receiver.object, edit) != NC_OK) return 5;
    value.tag = 1;
    value.payload.some.view = owned;
    if (edit.vtable->find(edit.object, &value) != NC_OK || value.tag != 0) return 6;

    NativeCallbackState callback_state = {thread, thread(), 0, 0};
    if (table->visit_child(root.object, &callback_state, on_native_boxed_actions) != NC_OK ||
        callback_state.calls != 1 || callback_state.value != NC_OK) return 7;

    /* The child is a leaf. Its failed slot never writes an out pair. */
    if (table->child(root.object, &read) != NC_OK) return 9;
    NativeBoxedActions unchanged = root;
    if (read.vtable->child(read.object, &unchanged) != NC_E_DROPPED ||
        unchanged.object != root.object || unchanged.vtable != root.vtable) return 10;
    if (table->child_mut(root.object, &edit) != NC_OK) return 11;
    if (edit.vtable->visit_child(edit.object, &callback_state, on_native_boxed_actions) != NC_OK ||
        callback_state.calls != 2 || callback_state.value != -1) return 12;
    return 0;
}

/* Different arms keep their own interface identity and ownership rule. */
int32_t nc_c_exercise_mixed_result(NativeBoxedActions receiver) {
    const NativeBoxedActionsTable *table = receiver.vtable;
    NativeAccess result;
    int32_t number = 0;
    if (table->access(receiver.object, 0, &result) != NC_OK || result.tag != 0 ||
        result.payload.read.vtable->value(result.payload.read.object, &number) != NC_OK || number != 73) return 1;
    if (table->access(receiver.object, 2, &result) != NC_OK || result.tag != 2 ||
        result.payload.own.view.vtable->value(result.payload.own.view.object, &number) != NC_OK || number != 73) return 2;
    if (nc_test_shared_release((NcRawSharedOwner){{result.payload.own.view.object, &result.payload.own.view.vtable->unknown}}) != 1) return 3;
    if (table->access(receiver.object, 1, &result) != NC_OK || result.tag != 1 ||
        result.payload.edit.vtable->invalidate(result.payload.edit.object) != NC_OK) return 4;
    return 0;
}

/* Passing the aggregate by value transfers the child into the Rust thunk. */
NcStatus nc_c_move_boxed_child(NativeBoxedActions root, NativeBoxedActions child) {
    return root.vtable->replace_child(root.object, child, UINT32_C(7));
}

/* Rust supplies the live objects and checks incoming raw owners. */
extern INativeValueAbi nc_rust_optional_borrow(void *object);
extern NativeValueOwner nc_rust_owned_optional_value(void *object);
extern NativeValueOwner nc_rust_stale_optional_value(void);
/* Status 1 has the usual success semantics for both absence and presence. */
NcStatus nc_c_adverse_optional_result(void *object, uint32_t mode, NativeOptionalValueOwner *out) {
    if (mode == 2) return NC_E_DROPPED; /* Leave output untouched. */
    if (mode == 0) {
        out->tag = 0;
        return INT32_C(1);
    }
    if (mode == 5) {
        out->tag = 17; /* Unknown tag. Leave the payload uninitialized. */
        return INT32_C(1);
    }
    out->tag = 1;
    if (mode == 3) {
        out->payload.some = nc_rust_stale_optional_value();
    } else if (mode == 6) {
        out->payload.some = nc_rust_owned_optional_value(object);
    } else {
        /* An incomplete raw proposal transfers no owner. */
        NativeValueOwner result = {0};
        if (mode == 1) result.view.object = (void *)(uintptr_t)1;
        if (mode == 4) result.view.vtable = (const INativeValueVTable *)(uintptr_t)1;
        out->payload.some = result;
    }
    return INT32_C(1);
}

/* Each successful return delivers its exact pair once, including absence. */
NcStatus nc_c_scoped_result(void *object, uint32_t mode, void *context, NativeValueCallback callback) {
    NativeOptionalValueBorrow absent = {0};
    switch (mode) {
        case 2: return NC_E_DROPPED;
        case 5: callback(context, (NativeOptionalValueBorrow){.tag = 99}); return INT32_C(1);
        case 7: callback(context, (NativeOptionalValueBorrow){1, {.some = nc_rust_optional_borrow(object)}}); return INT32_C(1);
        default: callback(context, absent); return INT32_C(1);
    }
}

/* A boxed owner borrow has the object/table layout and its own slot contract. */

int nc_c_exercise_owner_borrows(
    NcRawInterface receiver, NcRawSharedBorrow shared, NcSharedWeakRaw weak, NcRawBoxedBorrow boxed,
    NcStatus (*call)(void *, NcRawSharedBorrow, NcSharedWeakRaw, NcRawBoxedBorrow, int32_t *)
) {
    int32_t value = -1;
    if (call(receiver.object, shared, weak, boxed, &value) != NC_OK || value != 118)
        return 0;

    value = -1;
    if (call(receiver.object, (NcRawSharedBorrow){0}, weak, boxed, &value) != NC_E_POINTER || value != -1)
        return 0;
    if (call(receiver.object, shared, (NcSharedWeakRaw){0}, boxed, &value) != NC_E_POINTER || value != -1)
        return 0;
    return call(receiver.object, shared, weak, (NcRawBoxedBorrow){0}, &value) == NC_E_POINTER && value == -1;
}
