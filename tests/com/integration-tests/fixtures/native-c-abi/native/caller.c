#include "shared_provider.h"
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

_Static_assert(NC_COM_ABI_MAGIC == RUST_NC_COM_ABI_MAGIC, "header and Rust draft match");
_Static_assert(NC_COM_ABI_VERSION == RUST_NC_COM_ABI_VERSION, "header and Rust version match");
_Static_assert(sizeof(NcAbiDigest) == sizeof(void *), "signature view must be one pointer");

struct NcStaticUtf8 {
    const uint8_t *data;
    uint32_t len;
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
_Static_assert(sizeof(NcRawSharedLender) == sizeof(NcRawSharedOwner), "lender size");
_Static_assert(_Alignof(NcRawSharedOwner) == _Alignof(IUnknown), "owner alignment");
_Static_assert(offsetof(NcRawSharedOwner, view) == 0, "owner view offset");
_Static_assert(offsetof(NcRawSharedLender, view) == 0, "lender view offset");

/* Status selects the live union member. Success transfers one owner. */
typedef struct NcFactoryResult {
    NcStatus status;
    union { NcRawSharedOwner owner; uint8_t inactive[sizeof(NcRawSharedOwner)]; } payload;
} NcFactoryResult;

_Static_assert(offsetof(NcFactoryResult, payload) == sizeof(void *), "factory result payload alignment");
_Static_assert(sizeof(NcFactoryResult) == 3 * sizeof(void *), "factory result size");

/* Host operations exercised by this fixture have their exact C signatures. */
typedef struct NcPluginApi {
    size_t size;
    NcStatus (*register_plugin_descriptor)(const NcPluginDescriptor *, NcPluginInfo *);
    NcStatus (*load_plugin_library_utf8)(const uint8_t *, size_t, NcPluginInfo *);
    NcFactoryResult (*acquire_factory_plugin)(NcPluginRegistration, NcInterfaceId);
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
    size_t bytes, elements, value_depth, values, objects, object_depth;
} NcPersistenceLimits;
typedef NcStatus (*NcPersistenceWriteBytes)(void *, const uint8_t *, size_t);
struct NcPersistenceApi {
    size_t size;
    NcStatus (*create_context)(NcPersistenceContext **);
    void (*destroy_context)(NcPersistenceContext *);
    NcStatus (*register_factory)(NcPersistenceContext *, NcGuid, const NcRawSharedOwner *);
    NcStatus (*save_object_tree)(const NcRawSharedOwner *, NcPersistenceLimits, NcPersistenceWriteBytes, void *);
    NcStatus (*restore_object_tree)(const NcPersistenceContext *, const uint8_t *, size_t, NcPersistenceLimits, NcRawSharedOwner *);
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
    NcRawSharedLender object,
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
    int32_t null_reset_status;
    int32_t null_method_status;
    uint32_t add_ref_count;
    uint32_t release_extra_count;
    uint32_t release_query_count;
    uint32_t release_value_count;
    uint64_t buffer_sum;
    uint8_t filled_buffer[4];
    int32_t null_copy_from_status;
    int32_t null_copy_to_status;
    int32_t zero_copy_from_status;
    int32_t zero_copy_to_status;
    NativeAggregate aggregate;
} NativeCResults;

typedef struct NativeAbiLayouts {
    size_t interface_descriptor_size;
    size_t interface_qualified_name_offset;
    size_t interface_method_count_offset;
    size_t interface_methods_offset;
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
    size_t lender_size, lender_align, lender_view_offset;
    size_t weak_size, weak_align, weak_control_offset;
    size_t type_info_size, type_info_align, boxed_header_size, boxed_header_align;
} NativeAbiLayouts;

/* The ABI pair has no hidden allocation, header pointer, or ownership counter. */
_Static_assert(sizeof(IUnknown) == 2 * sizeof(void *), "raw capability must contain two pointer words");
_Static_assert(offsetof(IUnknown, object) == 0, "object is the first raw capability word");
_Static_assert(offsetof(IUnknown, vtable) == sizeof(void *), "vtable is the second raw capability word");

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
_Static_assert(sizeof(NcInterfaceDescriptor) == 80,
    "64-bit NcInterfaceDescriptor ABI size changed");
_Static_assert(offsetof(NcInterfaceDescriptor, method_count) == 64,
    "64-bit NcInterfaceDescriptor.method_count ABI offset changed");
_Static_assert(offsetof(NcInterfaceDescriptor, methods) == 72,
    "64-bit NcInterfaceDescriptor.methods ABI offset changed");
#elif UINTPTR_MAX == UINT32_MAX
_Static_assert(sizeof(NcInterfaceDescriptor) == 56,
    "32-bit NcInterfaceDescriptor ABI size changed");
_Static_assert(offsetof(NcInterfaceDescriptor, method_count) == 48,
    "32-bit NcInterfaceDescriptor.method_count ABI offset changed");
_Static_assert(offsetof(NcInterfaceDescriptor, methods) == 52,
    "32-bit NcInterfaceDescriptor.methods ABI offset changed");
#else
#error "native C ABI fixture supports only 32-bit and 64-bit targets"
#endif

int32_t nc_c_validate_abi_layouts(const NativeAbiLayouts *layouts) {
    if (layouts == 0) {
        return 0;
    }

    return
        layouts->interface_descriptor_size == sizeof(NcInterfaceDescriptor) &&
        layouts->interface_qualified_name_offset == offsetof(NcInterfaceDescriptor, qualified_name) &&
        layouts->interface_method_count_offset == offsetof(NcInterfaceDescriptor, method_count) &&
        layouts->interface_methods_offset == offsetof(NcInterfaceDescriptor, methods) &&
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
        layouts->lender_size == sizeof(NcRawSharedLender) &&
        layouts->lender_align == _Alignof(NcRawSharedLender) &&
        layouts->lender_view_offset == offsetof(NcRawSharedLender, view) &&
        layouts->weak_size == sizeof(NcSharedWeakRaw) &&
        layouts->weak_align == _Alignof(NcSharedWeakRaw) &&
        layouts->weak_control_offset == offsetof(NcSharedWeakRaw, control) &&
        layouts->type_info_size == sizeof(NcObjectTypeInfo) &&
        layouts->type_info_align == _Alignof(NcObjectTypeInfo) &&
        layouts->boxed_header_size == sizeof(NcBoxedLifetimeState) &&
        layouts->boxed_header_align == _Alignof(NcBoxedLifetimeState);
}

static int failed(NcStatus status) {
    return status < 0;
}

NcStatus nc_c_exercise_calculator(
    NcRawSharedLender unknown,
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
        nc_test_shared_retain((NcRawSharedLender){ calculator_unknown });
    results->release_extra_count =
        nc_test_shared_release((NcRawSharedOwner){ calculator_unknown });

    status = calculator.vtable->add(calculator.object, 2, 3, &results->sum);
    if (failed(status)) {
        goto release_calculator;
    }

    results->null_method_status = calculator.vtable->add(calculator.object, 1, 1, 0);
    if (results->null_method_status != pointer_status) {
        status = results->null_method_status;
        goto release_calculator;
    }

    results->reset_status = calculator.vtable->reset(calculator.object);
    if (failed(results->reset_status)) {
        status = results->reset_status;
        goto release_calculator;
    }

    results->null_reset_status = calculator.vtable->reset(0);
    if (results->null_reset_status != pointer_status) {
        status = results->null_reset_status;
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

    /* A required loan rejects absence and both half-null shapes without reading the surviving pointer. */
    const INativeValueAbi rejected_loans[] = {
        {NULL, NULL},
        {(void *)(uintptr_t)1, NULL},
        {NULL, (const INativeValueVTable *)(uintptr_t)1},
    };
    for (size_t i = 0; i < sizeof(rejected_loans) / sizeof(rejected_loans[0]); ++i) {
        int32_t unchanged = INT32_MIN;
        if (calculator.vtable->read_value(calculator.object, rejected_loans[i], &unchanged) != pointer_status ||
            unchanged != INT32_MIN) {
            status = -98;
            goto release_value;
        }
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

    results->null_copy_from_status = calculator.vtable->sum_buffer(
        calculator.object,
        0,
        1,
        0,
        &results->buffer_sum
    );
    if (results->null_copy_from_status != pointer_status) {
        status = results->null_copy_from_status;
        goto release_value;
    }

    results->null_copy_to_status = calculator.vtable->fill_buffer(
        calculator.object,
        0,
        1,
        0,
        &written
    );
    if (results->null_copy_to_status != pointer_status) {
        status = results->null_copy_to_status;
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
    NcRawSharedLender lender = { owned.view };
    NcRawSharedLender half = { { owned.view.object, NULL } };
    if (nc_test_shared_downgrade(half, &weak) != NC_E_POINTER || weak.control) return 0;
    if (nc_test_shared_downgrade(lender, NULL) != NC_E_POINTER ||
        nc_test_weak_clone(weak, &copy) != NC_E_POINTER || copy.control) return 0;
    if (nc_test_shared_retain(half) || nc_test_shared_release((NcRawSharedOwner){ half.view }))
        return 0;
    const IUnknownVTable *table = owned.view.vtable;
    if (nc_test_shared_select(half, requested, &table) != NC_E_POINTER || table) return 0;
    nc_test_weak_release(weak);
    if (nc_test_shared_downgrade(lender, &weak) != NC_OK) return 0;
    if ((void *)weak.control != owned.view.object) return 0;
    if (nc_test_weak_clone(weak, &copy) != NC_OK || copy.control != weak.control) return 0;
    NcInterfaceId stale = *requested;
    stale.abi_signature.digest = NULL;
    NcRawSharedOwner promoted = owned;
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
int32_t nc_c_exercise_choice_output(void *object, NativeChoiceOutput output,
    NcStatus pointer_status) {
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
    if (output(object, 0, 1, NULL, &written, &required) != pointer_status)
        return 0;
    if (output(object, 0, 0, NULL, NULL, &required) != pointer_status)
        return 0;
    return 1;
}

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

    /* Only the old prefix is readable. Rejection must precede any child access. */
    const struct { size_t size; uint32_t family, generation; } old_host = {
        sizeof(NcHostApi), 4, 23
    };
    if (plugin->acquire((const NcHostApi *)&old_host).status != incompatible) return 0;
    const struct { size_t size; uint32_t marker, version; } marked_v4_host = {
        sizeof(NcHostApi), UINT32_C(0x4e434f4d), 4
    };
    if (plugin->acquire((const NcHostApi *)&marked_v4_host).status != incompatible) return 0;
    const struct { size_t size; uint32_t marker, version; } previous_draft_host = {
        sizeof(NcHostApi), UINT32_C(0x4e434142), 4
    };
    if (plugin->acquire((const NcHostApi *)&previous_draft_host).status != incompatible) return 0;
    const struct { size_t size; uint32_t marker, version; } previous_owner_host = {
        sizeof(NcHostApi), UINT32_C(0x4e434146), 4
    };
    if (plugin->acquire((const NcHostApi *)&previous_owner_host).status != incompatible) return 0;
    const struct { size_t size; uint32_t marker, version; } preceding_draft_host = {
        sizeof(NcHostApi), UINT32_C(0x4e43414f), 4
    };
    return plugin->acquire((const NcHostApi *)&preceding_draft_host).status == incompatible;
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
    NcFactoryResult result = api->acquire_factory_plugin(found.registration, found.factory.interface);
    if (result.status != 0 || !result.payload.owner.view.object || !result.payload.owner.view.vtable) return 0;
    NcRawSharedOwner owner = result.payload.owner;
    if (nc_test_shared_release(owner) != 0) return 0;
    return api->acquire_factory_plugin(SIZE_MAX, found.factory.interface).status == range_error;
}

/* The required restore input is a bare pair passed by value. */
typedef struct IPersistenceFactoryVTable {
    IUnknownVTable unknown;
    NcStatus (*validate)(void *, uint32_t, uint64_t, uint64_t, const uint8_t *, uint32_t);
    NcStatus (*restore)(void *, uint32_t, uint64_t, uint64_t, const uint8_t *, NcRawInterface, NcRawSharedOwner *);
} IPersistenceFactoryVTable;

typedef struct IObjectChildrenVTable {
    IUnknownVTable unknown;
    NcStatus (*count)(void *, uint32_t *);
    NcStatus (*get)(void *, uint32_t, NcRawSharedOwner *);
} IObjectChildrenVTable;

typedef struct EmptyChildren {
    unsigned count_calls, get_calls;
} EmptyChildren;

static NcStatus empty_children_count(void *object, uint32_t *out) {
    EmptyChildren *children = object;
    ++children->count_calls;
    *out = 0;
    return NC_OK;
}

static NcStatus empty_children_get(void *object, uint32_t index, NcRawSharedOwner *out) {
    EmptyChildren *children = object;
    if (index != 0 || !out) return NC_E_INVALID_ARG;
    ++children->get_calls;
    return NC_E_OUT_OF_RANGE;
}

int32_t nc_c_call_persistence_restore(NcRawInterface factory, const NcInterfaceId *children_id, NcRawSharedOwner *output) {
    const IPersistenceFactoryVTable *table = (const IPersistenceFactoryVTable *)factory.vtable;
    const uint8_t state[] = {42};
    EmptyChildren children = {0};
    const IObjectChildrenVTable empty = { { children_id }, empty_children_count, empty_children_get };

    uint8_t different_digest[32];
    memcpy(different_digest, *children_id->abi_signature.digest, sizeof(different_digest));
    different_digest[0] ^= 1;
    NcInterfaceId wrong_signature = *children_id;
    wrong_signature.abi_signature.digest = (const uint8_t (*)[32])&different_digest;
    const IObjectChildrenVTable wrong_interface = { { table->unknown.interface_id }, empty_children_count, empty_children_get };
    const IObjectChildrenVTable wrong_signature_table = { { &wrong_signature }, empty_children_count, empty_children_get };
    const struct {
        NcRawInterface loan;
        NcStatus expected;
    } rejections[] = {
        { { NULL, NULL }, NC_E_POINTER },
        { { NULL, &empty.unknown }, NC_E_POINTER },
        { { &children, NULL }, NC_E_POINTER },
        { { &children, &wrong_interface.unknown }, NC_E_NOINTERFACE },
        { { &children, &wrong_signature_table.unknown }, NC_E_ABI_VERSION },
    };
    for (size_t i = 0; i < sizeof(rejections) / sizeof(rejections[0]); ++i) {
        NcRawSharedOwner rejected = { { &children, NULL } };
        NcStatus status = table->restore(factory.object, 1, 0, sizeof(state), state, rejections[i].loan, &rejected);
        if (status >= NC_OK) nc_test_shared_release(rejected);
        if (status != rejections[i].expected || rejected.view.object != &children || rejected.view.vtable)
            return 0;
    }
    if (children.count_calls || children.get_calls) return 0;

    NcRawInterface loan = { &children, &empty.unknown };
    NcRawSharedOwner restored = {0};
    if (table->restore(factory.object, 1, 0, sizeof(state), state, loan, &restored) != NC_OK)
        return 0;
    if (children.count_calls != 1 || children.get_calls != 1 || !restored.view.object || !restored.view.vtable) {
        nc_test_shared_release(restored);
        return 0;
    }
    *output = restored;
    return 1;
}

typedef struct NcSavedDocument {
    uint8_t bytes[1024];
    size_t len;
    unsigned calls;
    NcStatus status;
} NcSavedDocument;

/* The host lends the document only for this synchronous callback. */
static NcStatus receive_saved_document(void *context, const uint8_t *bytes, size_t len) {
    NcSavedDocument *document = context;
    if (++document->calls != 1 || !bytes || len > sizeof(document->bytes))
        return NC_E_INVALID_ARG;
    memcpy(document->bytes, bytes, len);
    document->len = len;
    return document->status;
}

/* Consumes the fixture owners and returns one new owner from the real host. */
NcStatus nc_c_exercise_persistence(const NcHostApi *host, NcGuid kind,
    NcRawSharedOwner factory, NcRawSharedOwner root, const uint8_t *expected, size_t expected_len,
    NcRawSharedOwner *output) {
    NcPersistenceContext *context = NULL;
    NcRawSharedOwner restored = {0};
    NcStatus outcome = NC_E_INVALID_ARG;
    const NcPersistenceApi *api = host->persistence;
    if (api->size != sizeof(*api) || api->create_context(&context) != NC_OK || !context)
        goto done;

    if (api->register_factory(context, kind, &factory) != NC_OK) goto done;
    uint32_t count = nc_test_shared_release(factory);
    factory = (NcRawSharedOwner){0};
    if (count != 1) goto done;

    const NcPersistenceLimits limits = { 1024, 32, 16, 128, 8, 8 };
    NcSavedDocument document = { .status = NC_E_CLOSED };
    const IUnknownVTable *root_table = root.view.vtable;
    if (api->save_object_tree(&root, limits, receive_saved_document, &document) != NC_E_CLOSED ||
        document.calls != 1) goto done;
    document.calls = 0;
    document.status = NC_OK;
    if (api->save_object_tree(&root, limits, receive_saved_document, &document) != NC_OK ||
        document.calls != 1 || document.len != expected_len ||
        memcmp(document.bytes, expected, document.len)) goto done;
    count = nc_test_shared_release(root);
    root = (NcRawSharedOwner){0};
    if (count != 0) goto done;

    /* A malformed document leaves output untouched before the successful retry. */
    NcRawSharedOwner rejected = { { document.bytes, root_table } };
    if (api->restore_object_tree(context, document.bytes, 1, limits, &rejected) != NC_E_INVALID_ARG ||
        rejected.view.object != document.bytes || rejected.view.vtable != root_table) goto done;
    if (api->restore_object_tree(context, document.bytes, document.len, limits, &restored) != NC_OK) goto done;
    *output = restored;
    restored = (NcRawSharedOwner){0};
    outcome = NC_OK;
done:
    nc_test_shared_release(restored);
    nc_test_shared_release(root);
    nc_test_shared_release(factory);
    if (context) api->destroy_context(context);
    return outcome;
}

/* The C provider publishes a fresh common-header allocation per result. */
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
static const IUnknownVTable ROOT_TABLE = { &ROOT_ID };
static const IUnknownVTable *const FACTORY_TABLES[] = { &ROOT_TABLE };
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

NcRawSharedLender nc_c_factory_lender(void) { return (NcRawSharedLender){ { factory_current, &FACTORY_TABLE } }; }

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
    if (!host) return native_factory_failure(NC_E_CLOSED);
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
_Static_assert(sizeof(NcObjectTypeInfo) == 4 * sizeof(void *), "object type information size");
_Static_assert(offsetof(NcObjectTypeInfo, destroy_value) == 0, "object cleanup callback offset");
_Static_assert(offsetof(NcObjectTypeInfo, deallocate) == sizeof(void *), "object deallocate callback offset");
_Static_assert(offsetof(NcObjectTypeInfo, interfaces) == 2 * sizeof(void *), "object catalog offset");
_Static_assert(offsetof(NcObjectTypeInfo, interface_count) == 3 * sizeof(void *), "object catalog length offset");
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

    const NcObjectTypeInfo boxed_info = { nc_c_boxed_destroy, nc_c_boxed_free, FACTORY_TABLES, 1 };
    NcBoxedCAllocation *boxed = malloc(sizeof(*boxed));
    if (!boxed) return 0;
    *boxed = (NcBoxedCAllocation){ { &boxed_info }, &boxed_counts };
    nc_c_dispose_boxed((IUnknown){ boxed, &ROOT_TABLE });
    return shared_counts.freed == 1 && boxed_counts.freed == 1 &&
        shared_counts.destroyed == 1 && boxed_counts.destroyed == 1;
}

/* Independently declared ValueOption payloads for these generated slots.
 * Inactive payload storage is never inspected or released. */
typedef struct NativeOptionalValueLoan {
    uint8_t present;
    INativeValueAbi payload;
} NativeOptionalValueLoan;
typedef struct NativeOptionalValueOwner {
    uint8_t present;
    NativeValueOwner payload;
} NativeOptionalValueOwner;
typedef void (*NativeValueVisit)(void *context, NativeOptionalValueLoan loan);
typedef struct NativeCapability NativeCapability;
typedef struct NativeBoxedActionsTable NativeBoxedActionsTable;
typedef struct NativeBoxedActions {
    void *object;
    const NativeBoxedActionsTable *vtable;
} NativeBoxedActions;
typedef struct NativeOptionalBoxedLoan {
    uint8_t present;
    NativeBoxedActions payload;
} NativeOptionalBoxedLoan;
typedef void (*NativeBoxedVisit)(void *context, NativeOptionalBoxedLoan loan);
struct NativeBoxedActionsTable {
    IUnknownVTable unknown;
    NcStatus (*find)(void *, NativeOptionalValueOwner *);
    NcStatus (*invalidate)(void *);
    NcStatus (*child)(void *, NativeBoxedActions *);
    NcStatus (*child_mut)(void *, NativeBoxedActions *);
    NcStatus (*visit_child)(void *, void *, NativeBoxedVisit);
    NcStatus (*replace_child)(void *, NativeBoxedActions, uint32_t);
};
typedef struct NativeCapabilityTable {
    IUnknownVTable unknown;
    NcStatus (*find)(void *, uint32_t, NativeOptionalValueOwner *);
    NcStatus (*load)(void *, uint32_t, NativeOptionalValueOwner *);
    NcStatus (*observed)(void *, uint32_t, void *, NativeValueVisit);
    NcStatus (*read)(void *, NativeOptionalValueLoan, int32_t *);
    NcStatus (*invalidate)(void *);
    NcStatus (*invalidate_borrowed)(void *, NativeBoxedActions);
    NcStatus (*stable)(void *, uint32_t, NativeOptionalValueLoan *);
    NcStatus (*direct_loan)(void *, uint32_t, NativeOptionalValueLoan *);
} NativeCapabilityTable;
struct NativeCapability {
    void *object;
    const NativeCapabilityTable *vtable;
};

/* Check Rust size, alignment and both offsets against all three payload shapes. */
int nc_c_matches_callable_slot_layout(size_t size, size_t alignment, size_t tag_offset, size_t payload_offset) {
#define MATCH_OPTION_LAYOUT(Type) \
    (size == sizeof(Type) && alignment == _Alignof(Type) && \
     tag_offset == offsetof(Type, present) && payload_offset == offsetof(Type, payload))
    return MATCH_OPTION_LAYOUT(NativeOptionalValueLoan) &&
        MATCH_OPTION_LAYOUT(NativeOptionalValueOwner) &&
        MATCH_OPTION_LAYOUT(NativeOptionalBoxedLoan);
#undef MATCH_OPTION_LAYOUT
}

/* The Rust harness supplies a portable thread-local address probe. */
typedef const void *(*NativeThreadProbe)(void);
typedef struct NativeVisitState {
    NativeThreadProbe thread;
    const void *initiating_thread;
    unsigned calls;
    int32_t value;
} NativeVisitState;

static int record_native_visit(NativeVisitState *state) {
    if (state->thread() != state->initiating_thread) return 0;
    state->calls++;
    return 1;
}

/* Delivery never retains the loan. Only a present tag selects the pair. */
static void visit_native_value(void *context, NativeOptionalValueLoan loan) {
    NativeVisitState *state = context;
    if (!record_native_visit(state)) return;
    if (loan.present == 0) {
        state->value = -1;
    } else if (loan.present == 1 && loan.payload.object && loan.payload.vtable) {
        if (loan.payload.vtable->value(loan.payload.object, &state->value) != NC_OK) {
            state->value = -2;
        }
    } else {
        state->value = -2;
    }
}

/* Use the exclusive result only inside the visit. The pair owns nothing. */
static void visit_native_boxed_actions(void *context, NativeOptionalBoxedLoan loan) {
    NativeVisitState *state = context;
    if (!record_native_visit(state)) return;
    if (loan.present == 0) {
        state->value = -1;
    } else if (loan.present == 1 && loan.payload.object && loan.payload.vtable) {
        state->value = loan.payload.vtable->invalidate(loan.payload.object);
    } else {
        state->value = -2;
    }
}

int32_t nc_c_exercise_callable_slots(NativeCapability receiver, NativeThreadProbe thread) {
    const NativeCapabilityTable *table = receiver.vtable;
    void *object = receiver.object;
    NativeOptionalValueOwner output = {0};
    NativeOptionalValueLoan absent_with_stale_pair = {0, {object, NULL}};
    NativeOptionalValueLoan present_half = {1, {object, NULL}};
    NativeOptionalValueLoan present_null = {1, {NULL, NULL}};
    NativeOptionalValueLoan invalid_tag = {2, {object, NULL}};
    NativeVisitState visitor = {thread, thread(), 0, 0};
    int32_t value;
    if (table->load(object, 0, &output) != NC_OK || output.present != 1 ||
        !output.payload.view.object || !output.payload.view.vtable) return 1;
    /* Sentinel payload bytes share no ownership; only output owns its credit. */
    NativeOptionalValueOwner other = {2, output.payload};
    if (table->find(object, 1, &other) != NC_OK || other.present != 0) return 2;
    other = (NativeOptionalValueOwner){2, output.payload};
    if (table->load(object, 2, &other) != NC_E_DROPPED || other.present != 2 ||
        other.payload.view.object != output.payload.view.object ||
        other.payload.view.vtable != output.payload.view.vtable) return 3;
    if (table->read(object, absent_with_stale_pair, &value) != NC_OK || value != -1) return 4;
    if (table->read(object, present_half, &value) != NC_E_POINTER || value != -1 ||
        table->read(object, present_null, &value) != NC_E_POINTER || value != -1 ||
        table->read(object, invalid_tag, &value) != NC_E_INVALID_TAG || value != -1) return 5;
    if (table->read(object, (NativeOptionalValueLoan){1, output.payload.view}, &value) != NC_OK ||
        value != 42) return 6;
    if (table->observed(object, 0, &visitor, visit_native_value) != NC_OK ||
        visitor.calls != 1 || visitor.value != 42) return 7;
    if (table->observed(object, 1, &visitor, visit_native_value) != NC_OK ||
        visitor.calls != 2 || visitor.value != -1) return 8;
    if (table->observed(object, 2, &visitor, visit_native_value) != NC_E_DROPPED || visitor.calls != 2) return 9;
    if (table->observed(object, 0, NULL, NULL) != NC_E_POINTER) return 10;
    if (table->invalidate(object) != NC_OK) return 11;
    INativeValueAbi owned = output.payload.view;
    if (owned.vtable->value(owned.object, &value) != NC_OK || value != 42) return 12;
    NativeOptionalValueLoan loan = {0};
    if (table->stable(object, 0, &loan) != NC_OK || loan.present != 1 ||
        loan.payload.object != owned.object || loan.payload.vtable != owned.vtable) return 13;
    /* The source remains live after the slot returns. This pair owns nothing. */
    if (loan.payload.vtable->value(loan.payload.object, &value) != NC_OK || value != 42) return 14;
    NativeOptionalValueLoan other_loan = {2, loan.payload};
    if (table->stable(object, 2, &other_loan) != NC_E_DROPPED || other_loan.present != 2 ||
        other_loan.payload.object != loan.payload.object || other_loan.payload.vtable != loan.payload.vtable) return 15;
    if (table->stable(object, 1, &other_loan) != NC_OK || other_loan.present != 0) return 16;
    if (nc_test_shared_release((NcRawSharedOwner){ { owned.object, &owned.vtable->unknown } }) != 1) return 17;
    return 0;
}

/* Exercise independent C dispatch through two receiver-bound out pairs and a
 * tagged callback slot. Each exclusive loan ends before the next root call. */
int32_t nc_c_exercise_boxed_loan_slots(NativeCapability receiver, NativeBoxedActions root,
                                     NativeThreadProbe thread) {
    const NativeBoxedActionsTable *table = root.vtable;
    NativeBoxedActions read = {0};
    NativeOptionalValueOwner value = {0};
    if (table->child(root.object, &read) != NC_OK || !read.object || !read.vtable) return 1;
    if (read.vtable->find(read.object, &value) != NC_OK || value.present != 1 ||
        !value.payload.view.object || !value.payload.view.vtable) return 2;
    int32_t number;
    INativeValueAbi owned = value.payload.view;
    NcStatus status = owned.vtable->value(owned.object, &number);
    nc_test_shared_release((NcRawSharedOwner){ { owned.object, &owned.vtable->unknown } });
    if (status != NC_OK || number != 42) return 3;

    NativeBoxedActions edit = {0};
    if (table->child_mut(root.object, &edit) != NC_OK || !edit.object || !edit.vtable) return 4;
    /* The shared child loan has ended. Transfer this reborrow for the call. */
    if (receiver.vtable->invalidate_borrowed(receiver.object, edit) != NC_OK) return 5;
    value = (NativeOptionalValueOwner){.present = 2};
    if (edit.vtable->find(edit.object, &value) != NC_OK || value.present != 0) return 6;

    NativeVisitState visitor = {thread, thread(), 0, 0};
    if (table->visit_child(root.object, &visitor, visit_native_boxed_actions) != NC_OK ||
        visitor.calls != 1 || visitor.value != NC_OK) return 7;
    if (table->child_mut(root.object, NULL) != NC_E_POINTER) return 8;

    /* The child is a leaf. Its failed slot never writes an out pair. */
    if (table->child(root.object, &read) != NC_OK) return 9;
    NativeBoxedActions unchanged = root;
    if (read.vtable->child(read.object, &unchanged) != NC_E_DROPPED ||
        unchanged.object != root.object || unchanged.vtable != root.vtable) return 10;
    if (table->child_mut(root.object, &edit) != NC_OK) return 11;
    if (edit.vtable->visit_child(edit.object, &visitor, visit_native_boxed_actions) != NC_OK ||
        visitor.calls != 2 || visitor.value != -1) return 12;
    return 0;
}

/* Passing the aggregate by value transfers the child into the Rust thunk. */
NcStatus nc_c_move_boxed_child(NativeBoxedActions root, NativeBoxedActions child) {
    return root.vtable->replace_child(root.object, child, UINT32_C(7));
}

/* An independently written C provider can violate a required out-pair slot by
 * delivering the shape only admitted by an optional slot. */
NcStatus nc_c_absent_required_boxed_result(void *object, NativeBoxedActions *out) {
    (void)object;
    *out = (NativeBoxedActions){0};
    return 0;
}

/* Rust supplies admitted live backing and owns raw transfer validation. */
extern INativeValueAbi nc_rust_optional_lender(void *object);
extern NativeValueOwner nc_rust_owned_optional_value(void *object);
extern NativeValueOwner nc_rust_stale_optional_value(void);
extern NcStatus nc_rust_write_value_from_raw(NativeValueOwner, NativeOptionalValueOwner *);

/* Status 1 has the usual success semantics for both absence and presence. */
NcStatus nc_c_adverse_optional_result(void *object, uint32_t mode, NativeOptionalValueOwner *out) {
    if (mode == 2) return NC_E_DROPPED; /* Leave output untouched. */
    if (mode == 3)
        return nc_rust_write_value_from_raw(nc_rust_stale_optional_value(), out);
    if (mode == 6) {
        NcStatus status = nc_rust_write_value_from_raw(nc_rust_owned_optional_value(object), out);
        return status == NC_OK ? INT32_C(1) : status;
    }
    if (mode == 0 || mode == 5) {
        /* These are live lender bytes, with no transferred ownership credit. */
        *out = (NativeOptionalValueOwner){mode == 0 ? 0 : 2, {nc_rust_optional_lender(object)}};
        return INT32_C(1);
    }
    /* An incomplete raw proposal transfers no owner. Its non-null word is unreadable. */
    NativeValueOwner result = {0};
    if (mode == 1) result.view.object = (void *)(uintptr_t)1;
    if (mode == 4) result.view.vtable = (const INativeValueVTable *)(uintptr_t)1;
    return nc_rust_write_value_from_raw(result, out);
}

/* Exercise the tag independently of the synchronous delivery count. */
NcStatus nc_c_adverse_scoped_result(void *object, uint32_t mode, void *context, NativeValueVisit visit) {
    NativeOptionalValueLoan absent = {0, {object, NULL}};
    NativeOptionalValueLoan half = {1, {object, NULL}};
    switch (mode) {
        case 1: visit(context, half); return NC_OK;
        case 2: return NC_E_DROPPED;
        case 3: visit(context, absent); visit(context, absent); return NC_OK;
        case 4: visit(context, absent); return NC_E_DROPPED;
        case 5: return NC_OK;
        case 6: visit(context, (NativeOptionalValueLoan){2, half.payload}); return NC_OK;
        case 7: visit(context, (NativeOptionalValueLoan){1, nc_rust_optional_lender(object)}); return INT32_C(1);
        default: visit(context, absent); return INT32_C(1);
    }
}
