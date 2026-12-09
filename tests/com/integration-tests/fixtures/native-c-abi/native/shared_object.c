#include "shared_object.h"
#include <stdlib.h>

#ifdef _MSC_VER
#include <malloc.h>
#endif

/* The Rust header is opaque. Only the bridge records its exact layout. */
#define NC_C_PAYLOAD_ALIGN 64
typedef struct NcCValue {
    NcLifecycleCounters *counters;
} NcCValue;

static NcSharedLayout storage_layout(void) {
    NcSharedLayout layout;
    if (nc_test_shared_layout(sizeof(NcCValue), NC_C_PAYLOAD_ALIGN, &layout) != NC_OK)
        abort();
    return layout;
}

static NcCValue *payload(void *object) {
    return (NcCValue *)((unsigned char *)object + storage_layout().payload_offset);
}

static void destroy_value(void *object) {
    ++payload(object)->counters->destroyed;
}

static void deallocate(void *object) {
    ++payload(object)->counters->freed;
#ifdef _MSC_VER
    _aligned_free(object);
#else
    free(object);
#endif
}

static const uint8_t root_digest[32] = NC_IUNKNOWN_ABI_DIGEST_INIT;
static const NcInterfaceId root_id = { NC_IUNKNOWN_IID_INIT, { &root_digest } };
static const NcObjectUnknownVTable root_table = {
    { &root_id }, { UINT32_C(0xe9b628e0), UINT16_C(0xe2a4), UINT16_C(0x54f4), { 0x82, 0xb1, 0x43, 0x4b, 0x10, 0x49, 0xb3, 0xf2 } },
    NULL, 0
};
static const IUnknownVTable *const tables[] = { &root_table.unknown };
static const NcObjectTypeInfo type_info = { destroy_value, deallocate, tables, 1 };

NcRawSharedOwner nc_c_new_shared(NcLifecycleCounters *counters) {
    const NcSharedLayout layout = storage_layout();
#ifdef _MSC_VER
    void *object = _aligned_malloc(layout.size, layout.align);
#else
    void *object = aligned_alloc(layout.align, layout.size);
#endif
    if (!object) return (NcRawSharedOwner){0};
    if ((uintptr_t)object % layout.align || (uintptr_t)payload(object) % NC_C_PAYLOAD_ALIGN)
        abort();
    if (nc_test_shared_init(object, &type_info) != NC_OK)
        abort();
    *payload(object) = (NcCValue){ counters };
    return (NcRawSharedOwner){ { object, &root_table.unknown } };
}
