#include "shared_object.h"
#include "method_result.h"
#include <stdlib.h>
#include <string.h>

typedef NcRawInterface IUnknown;
typedef struct NcStaticUtf8 NcStaticUtf8;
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

typedef NcStatus (*NcInspectPluginDescriptorCallback)(const NcPluginDescriptor *, void *);

/* Host operations exercised by this fixture have their exact C signatures. */
typedef struct NcPluginApi {
    size_t size;
    NcStatus (*register_plugin_descriptor)(const NcPluginDescriptor *, NcPluginInfo *);
    NcStatus (*load_plugin_library_utf8)(const uint8_t *, size_t, NcPluginInfo *);
    NcStatus (*bind_factory_plugin)(NcPluginRegistration, NcInterfaceId, NcBoundFactory *);
    NcStatus (*plugin_info)(NcGuid, NcPluginInfo *);
    size_t (*plugin_count)(void);
    NcStatus (*plugin_infos)(NcPluginInfo *, size_t, size_t *);
    NcStatus (*inspect_plugin_library_utf8)(const uint8_t *, size_t, NcInspectPluginDescriptorCallback, void *);
} NcPluginApi;

_Static_assert(offsetof(NcPluginApi, inspect_plugin_library_utf8) == 7 * sizeof(size_t), "inspection slot");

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
    void (*value)(void *self, int32_t *out);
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
    void (*add)(void *self, int32_t a, int32_t b, int32_t *out);
    void (*reset)(void *self);
    void (*make_value)(void *self, int32_t value, NativeValueOwner *out);
    void (*read_value)(void *self, INativeValueAbi value, int32_t *out);
    void (*sum_buffer)(
        void *self,
        uint64_t offset,
        uint64_t len,
        const uint8_t *input,
        uint64_t *out
    );
    void (*fill_buffer)(
        void *self,
        uint64_t offset,
        uint64_t len,
        uint8_t *output,
        uint64_t *written,
        UnitResult *result
    );
    void (*transform)(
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
    uint32_t add_ref_count;
    uint32_t release_extra_count;
    uint32_t release_query_count;
    uint32_t release_value_count;
    uint64_t buffer_sum;
    uint8_t filled_buffer[4];
    NativeAggregate aggregate;
} NativeCResults;

typedef struct NativeAbiLayouts {
    size_t identity_size, identity_align, identity_digest_offset;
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

_Static_assert(offsetof(NcInterfaceId, iid) == 0, "identity begins with the IID");
_Static_assert(offsetof(NcInterfaceId, abi_signature) == 16, "digest follows the IID");
_Static_assert(sizeof(NcInterfaceId) == 16 + sizeof(void *), "one digest pointer follows the IID");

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
_Static_assert(sizeof(NcPluginApi) == 64,
    "64-bit NcPluginApi must contain eight words");
#elif UINTPTR_MAX == UINT32_MAX
_Static_assert(sizeof(NcPluginApi) == 32,
    "32-bit NcPluginApi must contain eight words");
#else
#error "native C ABI fixture supports only 32-bit and 64-bit targets"
#endif

int32_t nc_c_validate_abi_layouts(const NativeAbiLayouts *layouts) {
    if (layouts == 0) {
        return 0;
    }

    return
        layouts->identity_size == sizeof(NcInterfaceId) &&
        layouts->identity_align == _Alignof(NcInterfaceId) &&
        layouts->identity_digest_offset == offsetof(NcInterfaceId, abi_signature) &&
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
    calculator.vtable->base.value(calculator.object, &inherited);
    if (inherited != 23) {
        status = -99;
        goto release_calculator;
    }

    results->add_ref_count =
        nc_test_shared_retain((NcRawSharedBorrow){ calculator_unknown });
    results->release_extra_count =
        nc_test_shared_release((NcRawSharedOwner){ calculator_unknown });

    calculator.vtable->add(calculator.object, 2, 3, &results->sum);
    calculator.vtable->reset(calculator.object);
    NativeValueOwner value;
    calculator.vtable->make_value(calculator.object, 42, &value);
    if (!value.view.object || !value.view.vtable) {
        status = pointer_status;
        goto release_calculator;
    }
    value.view.vtable->value(value.view.object, &results->made_value);
    calculator.vtable->read_value(calculator.object, value.view, &results->borrowed_value);

    const uint8_t input[] = {1, 2, 3, 4};
    calculator.vtable->sum_buffer(calculator.object, 15, sizeof(input), input, &results->buffer_sum);
    uint64_t written = UINT64_MAX;
    UnitResult filled;
    calculator.vtable->fill_buffer(calculator.object, 7, sizeof(results->filled_buffer),
                                   results->filled_buffer, &written, &filled);
    if (filled.tag != 0 || filled.payload.ok != 0 || written != sizeof(results->filled_buffer)) {
        status = NC_E_INVALID_ARG;
        goto release_value;
    }

    uint64_t zero_sum = UINT64_MAX;
    calculator.vtable->sum_buffer(calculator.object, 0, 0, NULL, &zero_sum);
    calculator.vtable->fill_buffer(calculator.object, 0, 0, NULL, &written, &filled);
    if (zero_sum != 0 || filled.tag != 0 || filled.payload.ok != 0 || written != 0) {
        status = NC_E_INVALID_ARG;
        goto release_value;
    }

    /* The first byte fits and the second overflows. No prefix can be
     * published after this application error, even after a partial write. */
    uint8_t discarded[2];
    written = UINT64_MAX;
    calculator.vtable->fill_buffer(calculator.object, 255, 2, discarded, &written, &filled);
    if (filled.tag != 1 || filled.payload.err != NC_E_OUT_OF_RANGE || written != 0) {
        status = NC_E_INVALID_ARG;
        goto release_value;
    }

    const NativeAggregate aggregate = {3, 5, 11};
    calculator.vtable->transform(calculator.object, aggregate, &results->aggregate);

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
    int32_t tag; /* NativeChoice declares i32. Its method result keeps an i64 tag. */
    union {
        struct { uint8_t enabled; } flag; /* Valid bool bytes are exactly 0 and 1. */
        struct { uint8_t empty; } empty; /* Ignored for the unit alternative. */
    } payload;
} NativeChoiceWire;
_Static_assert(offsetof(NativeChoiceWire, payload) == 4 && sizeof(NativeChoiceWire) == 8, "NativeChoice: i32");

/* The malformed mode initializes an unrestricted tag for the checked caller. */
void nc_c_copied_choice(void *object, uint32_t mode, NativeChoiceWire *out) {
    (void)object;
    out->tag = mode == 1 ? INT32_MAX : 0;
    if (out->tag == 0) out->payload.flag.enabled = 1;
}

DECLARE_RESULT(ChoiceResult, NativeChoiceWire);

/* Err(0) is data. An unknown tag has no active payload. */
void nc_c_checked_choice(void *object, uint32_t mode, ChoiceResult *out) {
    if (mode == 2 || mode == 3) {
        out->tag = 1;
        out->payload.err = mode == 2 ? NC_E_DROPPED : NC_OK;
    } else if (mode == 4) {
        out->tag = 99;
    } else {
        out->tag = 0;
        nc_c_copied_choice(object, mode, &out->payload.ok);
    }
}

/* This test runs alone in a fresh process. Check the opaque pointer by identity
 * before using the borrowed descriptor. No library pointer escapes the call. */
static size_t inspection_calls;
static NcGuid expected_plugin;

static NcStatus inspect_descriptor(const NcPluginDescriptor *plugin, void *context) {
    static const char name[] = "nc.tests.provenance";
    ++inspection_calls;
    if (context != &inspection_calls || !plugin ||
        plugin->abi_magic != NC_COM_ABI_MAGIC || plugin->abi_version != NC_COM_ABI_VERSION ||
        memcmp(&expected_plugin, &plugin->plugin_id, sizeof(NcGuid)) != 0 ||
        plugin->qualified_name.len != sizeof(name) - 1 ||
        memcmp(plugin->qualified_name.data, name, sizeof(name) - 1) != 0)
        return NC_E_INVALID_ARG;
    return NC_E_CLOSED;
}

/* Inspect before publishing, then enumerate one static and one dynamic entry.
 * Byte comparisons cover only untouched storage, never written record padding. */
int32_t nc_c_exercise_catalog(const NcPluginApi *api, const NcPluginDescriptor *linked,
                              const uint8_t *path, size_t path_len, NcGuid dynamic_id) {
    NcPluginInfo info, records[3];
    unsigned char untouched[sizeof(records)];
    size_t len = SIZE_MAX;
    expected_plugin = dynamic_id;
    if (api->plugin_count() != 0 ||
        api->inspect_plugin_library_utf8(path, path_len, inspect_descriptor, &inspection_calls) != NC_E_CLOSED ||
        inspection_calls != 1 || api->plugin_count() != 0 ||
        api->plugin_info(dynamic_id, &info) != NC_E_NOT_FOUND) return 0;

    if (api->register_plugin_descriptor(linked, &info) != NC_OK ||
        api->load_plugin_library_utf8(path, path_len, &info) != NC_OK ||
        api->plugin_count() != 2) return 0;

    memset(untouched, 0xa5, sizeof(untouched));
    memcpy(records, untouched, sizeof(records));
    if (api->plugin_infos(records, 1, &len) != NC_E_INSUFFICIENT_BUFFER || len != 2 ||
        memcmp(records, untouched, sizeof(records)) != 0) return 0;

    len = SIZE_MAX;
    return api->plugin_infos(records, 3, &len) == NC_OK && len == 2 &&
        records[0].registration == 0 && records[1].registration == 1 &&
        memcmp(&records[0].plugin_id, &linked->plugin_id, sizeof(NcGuid)) == 0 &&
        memcmp(&records[1].plugin_id, &dynamic_id, sizeof(NcGuid)) == 0 &&
        records[0].library_path.len == 0 && records[1].library_path.len == path_len &&
        records[1].library_path.data != NULL && memcmp(records[1].library_path.data, path, path_len) == 0 &&
        memcmp(&records[2], untouched, sizeof(NcPluginInfo)) == 0;
}

/* Real generated Rust thunk, using the same C calling convention as plugin slots. */
typedef void (*NativeChoiceEcho)(void *, NativeChoiceWire, ChoiceResult *);

/* The explicit result reports malformed input before entering the method. */
int32_t nc_c_exercise_choice(void *object, NativeChoiceEcho echo, int32_t invalid_tag, int32_t invalid_bool) {
    NativeChoiceWire input = {0};
    ChoiceResult output;
    input.tag = 1;
    input.payload.empty.empty = 255; /* Inactive bytes must not be validated/read. */
    echo(object, input, &output);
    if (output.tag != 0 || output.payload.ok.tag != 1) return 0;
    input.tag = 0;
    for (uint8_t enabled = 0; enabled < 2; ++enabled) {
        input.payload.flag.enabled = enabled;
        echo(object, input, &output);
        if (output.tag != 0 || output.payload.ok.tag != 0 ||
            output.payload.ok.payload.flag.enabled != enabled) return 0;
    }
    input.payload.flag.enabled = 2;
    echo(object, input, &output);
    if (output.tag != 1 || output.payload.err != invalid_bool) return 0;
    input.tag = -1;
    echo(object, input, &output);
    return output.tag == 1 && output.payload.err == invalid_tag;
}

/* Generic output uses four arguments, plus the ordinary required-total return. */
typedef void (*NativeChoiceOutput)(void *, uint64_t, uint64_t,
    NativeChoiceWire *, uint64_t *, U32Result *);

/* These initialized C bytes are intentionally invalid as native Rust bool/enums.
 * The new thunk must only write them, then publish the explicit initialized prefix. */
int32_t nc_c_exercise_choice_output(void *object, NativeChoiceOutput output) {
    NativeChoiceWire slots[3];
    memset(slots, 0x55, sizeof(slots));
    /* Preserve the spare slot's padding as well as its fields. */
    unsigned char tail[sizeof slots[2]];
    memcpy(tail, &slots[2], sizeof tail);
    uint64_t written = UINT64_MAX;
    U32Result required;
    output(object, 0, 3, slots, &written, &required);
    if (required.tag != 0 || required.payload.ok != 2 || written != 2 || slots[0].tag != 0 ||
        slots[0].payload.flag.enabled != 1 || slots[1].tag != 1 ||
        memcmp(&slots[2], tail, sizeof tail) != 0) return 0;
    /* Zero capacity is a valid query; required total is not its written count. */
    output(object, 0, 0, NULL, &written, &required);
    if (required.tag != 0 || required.payload.ok != 2 || written != 0) return 0;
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
    void (*byte_len)(void *, U64Result *);
    void (*copy_to)(void *, uint64_t, uint64_t, uint8_t *, uint64_t *, U64Result *);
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
    uint64_t length = 0, written = 0;
    U64Result copied;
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
    output_table->byte_len(output_owner.object, &copied);
    if (copied.tag != 0) goto done;
    length = copied.payload.ok;
    if (length < 2 || length > sizeof(document)) goto done;
    written = UINT64_MAX;
    output_table->copy_to(output_owner.object, 0, 1, document, &written, &copied);
    if (copied.tag != 1 || copied.payload.err != NC_E_OUT_OF_RANGE || written != 0) goto done;
    output_table->copy_to(output_owner.object, 0, sizeof(document), document, &written, &copied);
    if (copied.tag != 0 || written != length || copied.payload.ok != length) goto done;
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
DECLARE_RESULT(BorrowResult, NativeOptionalValueBorrow);
DECLARE_RESULT(OwnerResult, NativeOptionalValueOwner);
typedef void (*NativeValueCallback)(void *context, BorrowResult borrow);
typedef struct NativeBorrow {
    int64_t tag;
    union { uint8_t missing; INativeValueAbi view; int32_t number; } payload;
} NativeBorrow;
typedef struct NativeResultBorrow {
    int64_t tag;
    union { INativeValueAbi ok; int32_t err; } payload;
} NativeResultBorrow;
DECLARE_RESULT(TaggedBorrowResult, NativeBorrow);
DECLARE_RESULT(VisitResult, NativeResultBorrow);
typedef void (*NativeResultBorrowCallback)(void *, VisitResult);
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
DECLARE_RESULT(ChildResult, NativeBoxedActions);
DECLARE_RESULT(AccessResult, NativeAccess);
struct NativeBoxedActionsTable {
    IUnknownVTable unknown;
    void (*find)(void *, NativeOptionalValueOwner *);
    void (*invalidate)(void *);
    void (*child)(void *, ChildResult *);
    void (*child_mut)(void *, ChildResult *);
    NcStatus (*visit_child)(void *, void *, NativeBoxedCallback);
    void (*replace_child)(void *, NativeBoxedActions, uint32_t, UnitResult *);
    void (*access)(void *, uint32_t, AccessResult *);
};
typedef struct NativeCapabilityTable {
    IUnknownVTable unknown;
    void (*find)(void *, uint32_t, OwnerResult *);
    void (*load)(void *, uint32_t, OwnerResult *);
    NcStatus (*observed)(void *, uint32_t, void *, NativeValueCallback);
    void (*read)(void *, NativeOptionalValueBorrow, I32Result *);
    void (*invalidate)(void *, UnitResult *);
    void (*invalidate_borrowed)(void *, NativeBoxedActions);
    void (*stable)(void *, uint32_t, BorrowResult *);
    void (*direct_borrow)(void *, uint32_t, BorrowResult *);
    void (*read_borrow)(void *, NativeBorrow, I32Result *);
    void (*find_borrow)(void *, uint32_t, TaggedBorrowResult *);
    NcStatus (*visit_borrow)(void *, uint32_t, void *, NativeResultBorrowCallback);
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
int nc_c_matches_tagged_owner_layout(size_t size, size_t alignment, size_t payload, size_t owner) {
    return size == sizeof(OwnerResult) && alignment == _Alignof(OwnerResult) &&
        payload == offsetof(OwnerResult, payload) &&
        owner == offsetof(OwnerResult, payload.ok.payload.some);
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
static void on_native_value(void *context, BorrowResult delivery) {
    NativeCallbackState *state = context;
    if (!record_native_callback(state)) return;
    if (delivery.tag != 0) {
        state->value = delivery.tag == 1 ? delivery.payload.err : NC_E_INVALID_TAG;
        return;
    }
    NativeOptionalValueBorrow borrow = delivery.payload.ok;
    if (borrow.tag == 0) {
        state->value = -1;
    } else if (borrow.tag == 1) {
        borrow.payload.some.vtable->value(borrow.payload.some.object, &state->value);
    } else {
        state->value = NC_E_INVALID_TAG;
    }
}

/* Both Result alternatives are data delivered on successful dispatch. */
static void on_result_borrow(void *context, VisitResult delivery) {
    NativeCallbackState *state = context;
    if (!record_native_callback(state)) return;
    if (delivery.tag != 0) {
        state->value = delivery.tag == 1 ? delivery.payload.err : NC_E_INVALID_TAG;
        return;
    }
    NativeResultBorrow borrow = delivery.payload.ok;
    if (borrow.tag == 1) {
        state->value = borrow.payload.err;
    } else if (borrow.tag == 0) {
        borrow.payload.ok.vtable->value(borrow.payload.ok.object, &state->value);
    } else {
        state->value = NC_E_INVALID_TAG;
    }
}

/* Use the exclusive result only inside the callback. The pair owns nothing. */
static void on_native_boxed_actions(void *context, NativeOptionalBoxedBorrow borrow) {
    NativeCallbackState *state = context;
    if (!record_native_callback(state)) return;
    if (borrow.tag == 1) {
        borrow.payload.some.vtable->invalidate(borrow.payload.some.object);
        state->value = NC_OK;
    } else {
        state->value = borrow.tag == 0 ? -1 : NC_E_INVALID_TAG;
    }
}

int32_t nc_c_exercise_callable_slots(NativeCapability receiver, NativeThreadProbe thread) {
    const NativeCapabilityTable *table = receiver.vtable;
    void *object = receiver.object;
    OwnerResult result;
    NativeOptionalValueBorrow absent = {0};
    NativeCallbackState callback_state = {thread, thread(), 0, 0};
    int32_t value;
    table->load(object, 0, &result);
    if (result.tag != 0) return 1;
    NativeOptionalValueOwner output = result.payload.ok;
    if (output.tag != 1 || !output.payload.some.view.object || !output.payload.some.view.vtable) return 1;
    table->find(object, 1, &result);
    if (result.tag != 0 || result.payload.ok.tag != 0) return 2;
    table->load(object, 2, &result);
    if (result.tag != 1 || result.payload.err != NC_E_DROPPED) return 3;
    I32Result decoded;
    table->read(object, (NativeOptionalValueBorrow){.tag = 99}, &decoded);
    if (decoded.tag != 1 || decoded.payload.err != NC_E_INVALID_TAG) return 18;
    table->read(object, (NativeOptionalValueBorrow){1, {.some = {NULL, NULL}}}, &decoded);
    if (decoded.tag != 1 || decoded.payload.err != NC_E_POINTER) return 19;
    table->read(object, absent, &decoded);
    if (decoded.tag != 0 || decoded.payload.ok != -1) return 4;
    table->read(object, (NativeOptionalValueBorrow){1, {.some = output.payload.some.view}}, &decoded);
    if (decoded.tag != 0 || decoded.payload.ok != 42) return 6;
    if (table->observed(object, 0, &callback_state, on_native_value) != NC_OK ||
        callback_state.calls != 1 || callback_state.value != 42) return 7;
    if (table->observed(object, 1, &callback_state, on_native_value) != NC_OK ||
        callback_state.calls != 2 || callback_state.value != -1) return 8;
    if (table->observed(object, 2, &callback_state, on_native_value) != NC_OK ||
        callback_state.calls != 3 || callback_state.value != NC_E_DROPPED) return 9;
    UnitResult invalidated;
    table->invalidate(object, &invalidated);
    if (invalidated.tag != 0 || invalidated.payload.ok != 0) return 11;
    INativeValueAbi owned = output.payload.some.view;
    owned.vtable->value(owned.object, &value);
    if (value != 42) return 12;
    BorrowResult borrowed;
    table->stable(object, 0, &borrowed);
    if (borrowed.tag != 0) return 13;
    NativeOptionalValueBorrow borrow = borrowed.payload.ok;
    if (borrow.tag != 1 || borrow.payload.some.object != owned.object || borrow.payload.some.vtable != owned.vtable) return 13;
    /* The source remains live after the slot returns. This pair owns nothing. */
    borrow.payload.some.vtable->value(borrow.payload.some.object, &value);
    if (value != 42) return 14;
    table->stable(object, 2, &borrowed);
    if (borrowed.tag != 1 || borrowed.payload.err != NC_E_DROPPED) return 15;
    table->stable(object, 1, &borrowed);
    if (borrowed.tag != 0 || borrowed.payload.ok.tag != 0) return 16;
    TaggedBorrowResult tagged;
    table->find_borrow(object, 0, &tagged);
    if (tagged.tag != 0 || tagged.payload.ok.tag != 1 ||
        tagged.payload.ok.payload.view.object != owned.object || tagged.payload.ok.payload.view.vtable != owned.vtable) return 20;
    table->read_borrow(object, tagged.payload.ok, &decoded);
    if (decoded.tag != 0 || decoded.payload.ok != 42) return 21;
    table->find_borrow(object, 1, &tagged);
    if (tagged.tag != 0 || tagged.payload.ok.tag != 2 || tagged.payload.ok.payload.number != 17) return 22;
    table->read_borrow(object, tagged.payload.ok, &decoded);
    if (decoded.tag != 0 || decoded.payload.ok != 17) return 23;
    table->read_borrow(object, (NativeBorrow){.tag = -1}, &decoded);
    if (decoded.tag != 1 || decoded.payload.err != NC_E_INVALID_TAG) return 24;
    if (table->visit_borrow(object, 0, &callback_state, on_result_borrow) != NC_OK ||
        callback_state.calls != 4 || callback_state.value != 42) return 25;
    if (table->visit_borrow(object, 1, &callback_state, on_result_borrow) != NC_OK ||
        callback_state.calls != 5 || callback_state.value != 17) return 26;
    if (table->visit_borrow(object, 2, &callback_state, on_result_borrow) != NC_OK ||
        callback_state.calls != 6 || callback_state.value != NC_E_DROPPED) return 27;
    if (nc_test_shared_release((NcRawSharedOwner){ { owned.object, &owned.vtable->unknown } }) != 1) return 17;
    return 0;
}

/* Exercise independent C dispatch through two receiver-bound out pairs and a
 * tagged callback slot. Each exclusive borrow ends before the next root call. */
int32_t nc_c_exercise_boxed_borrow_slots(NativeCapability receiver, NativeBoxedActions root,
                                     NativeThreadProbe thread) {
    const NativeBoxedActionsTable *table = root.vtable;
    ChildResult child;
    NativeOptionalValueOwner value = {0};
    table->child(root.object, &child);
    if (child.tag != 0) return 1;
    NativeBoxedActions read = child.payload.ok;
    if (!read.object || !read.vtable) return 1;
    read.vtable->find(read.object, &value);
    if (value.tag != 1 || !value.payload.some.view.object || !value.payload.some.view.vtable) return 2;
    int32_t number;
    INativeValueAbi owned = value.payload.some.view;
    owned.vtable->value(owned.object, &number);
    nc_test_shared_release((NcRawSharedOwner){ { owned.object, &owned.vtable->unknown } });
    if (number != 42) return 3;

    table->child_mut(root.object, &child);
    if (child.tag != 0) return 4;
    NativeBoxedActions edit = child.payload.ok;
    if (!edit.object || !edit.vtable) return 4;
    /* The shared child borrow has ended. Transfer this reborrow for the call. */
    receiver.vtable->invalidate_borrowed(receiver.object, edit);
    value.tag = 1;
    value.payload.some.view = owned;
    edit.vtable->find(edit.object, &value);
    if (value.tag != 0) return 6;

    NativeCallbackState callback_state = {thread, thread(), 0, 0};
    if (table->visit_child(root.object, &callback_state, on_native_boxed_actions) != NC_OK ||
        callback_state.calls != 1 || callback_state.value != NC_OK) return 7;

    /* The leaf delivers an error instead of another child tagged. */
    table->child(root.object, &child);
    if (child.tag != 0) return 9;
    read = child.payload.ok;
    read.vtable->child(read.object, &child);
    if (child.tag != 1 || child.payload.err != NC_E_DROPPED) return 10;
    table->child_mut(root.object, &child);
    if (child.tag != 0) return 11;
    edit = child.payload.ok;
    if (edit.vtable->visit_child(edit.object, &callback_state, on_native_boxed_actions) != NC_OK ||
        callback_state.calls != 2 || callback_state.value != -1) return 12;
    return 0;
}

/* Different arms keep their own interface identity and ownership rule. */
int32_t nc_c_exercise_mixed_result(NativeBoxedActions receiver) {
    const NativeBoxedActionsTable *table = receiver.vtable;
    AccessResult result;
    int32_t number = 0;
    table->access(receiver.object, 0, &result);
    if (result.tag != 0 || result.payload.ok.tag != 0) return 1;
    INativeValueAbi read = result.payload.ok.payload.read;
    read.vtable->value(read.object, &number);
    if (number != 73) return 1;
    table->access(receiver.object, 2, &result);
    if (result.tag != 0 || result.payload.ok.tag != 2) return 2;
    INativeValueAbi own = result.payload.ok.payload.own.view;
    number = 0;
    own.vtable->value(own.object, &number);
    if (nc_test_shared_release((NcRawSharedOwner){{own.object, &own.vtable->unknown}}) != 1) return 3;
    if (number != 73) return 2;
    table->access(receiver.object, 1, &result);
    if (result.tag != 0 || result.payload.ok.tag != 1) return 4;
    NativeBoxedActions edit = result.payload.ok.payload.edit;
    edit.vtable->invalidate(edit.object);
    return 0;
}

/* Passing the aggregate by value transfers the child into the Rust thunk. */
NcStatus nc_c_move_boxed_child(NativeBoxedActions root, NativeBoxedActions child) {
    UnitResult result;
    root.vtable->replace_child(root.object, child, UINT32_C(7), &result);
    if (result.tag == 1) return result.payload.err;
    return result.tag == 0 && result.payload.ok == 0 ? NC_OK : NC_E_INVALID_ARG;
}

/* Rust supplies the live objects and checks incoming raw owners. */
extern INativeValueAbi nc_rust_optional_borrow(void *object);
extern NativeValueOwner nc_rust_owned_optional_value(void *object);
extern NativeValueOwner nc_rust_stale_optional_value(void);
/* Every return initializes a tag and the selected payload. A malformed
 * nested tag deliberately leaves both nested payload arms inactive. */
void nc_c_adverse_optional_result(void *object, uint32_t mode, OwnerResult *result) {
    if (mode == 2) {
        result->tag = 1;
        result->payload.err = NC_E_DROPPED;
        return;
    }
    result->tag = 0;
    NativeOptionalValueOwner *out = &result->payload.ok;
    if (mode == 0) {
        out->tag = 0;
        out->payload.none = 0;
        return;
    }
    if (mode == 5) {
        out->tag = 17; /* Unknown tag. Leave the payload uninitialized. */
        return;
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
}

/* Each successful return delivers its exact pair once, including absence. */
NcStatus nc_c_scoped_result(void *object, uint32_t mode, void *context, NativeValueCallback callback) {
    if (mode == 2) return NC_E_DROPPED;
    BorrowResult result = {0};
    if (mode == 5) result.payload.ok.tag = 99;
    if (mode == 6) {
        result.tag = 1;
        result.payload.err = NC_E_DROPPED;
    }
    if (mode == 7) {
        result.payload.ok.tag = 1;
        result.payload.ok.payload.some = nc_rust_optional_borrow(object);
    }
    callback(context, result);
    return INT32_C(1);
}

/* A boxed owner borrow has the object/table layout and its own slot contract. */

int nc_c_exercise_owner_borrows(
    NcRawInterface receiver, NcRawSharedBorrow shared, NcSharedWeakRaw weak, NcRawBoxedBorrow boxed,
    void (*call)(void *, NcRawSharedBorrow, NcSharedWeakRaw, NcRawBoxedBorrow, I32Result *)
) {
    I32Result value;
    call(receiver.object, shared, weak, boxed, &value);
    if (value.tag != 0 || value.payload.ok != 118) return 0;

    value.tag = -1;
    call(receiver.object, (NcRawSharedBorrow){0}, weak, boxed, &value);
    if (value.tag != 1 || value.payload.err != NC_E_POINTER) return 0;
    value.tag = -1;
    call(receiver.object, shared, (NcSharedWeakRaw){0}, boxed, &value);
    if (value.tag != 1 || value.payload.err != NC_E_POINTER) return 0;
    value.tag = -1;
    call(receiver.object, shared, weak, (NcRawBoxedBorrow){0}, &value);
    return value.tag == 1 && value.payload.err == NC_E_POINTER;
}
