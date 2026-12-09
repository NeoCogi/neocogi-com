#ifndef NC_TEST_ABI_FIXTURE_H
#define NC_TEST_ABI_FIXTURE_H

#include <stddef.h>
#include <stdint.h>

#ifdef __cplusplus
extern "C" {
#endif

/* Independent C wire declarations for the native ABI regression fixture. */
#define NC_COM_ABI_MAGIC UINT32_C(0x4e434241)
#define NC_COM_ABI_VERSION UINT32_C(4)

typedef int32_t NcStatus;
enum {
    NC_OK = 0,
    NC_E_NOINTERFACE = -1,
    NC_E_POINTER = -2,
    NC_E_INVALID_TAG = -3,
    NC_E_INVALID_ARG = -4,
    NC_E_ABI_VERSION = -5,
    NC_E_OUT_OF_RANGE = -6,
    NC_E_NOT_FOUND = -7,
    NC_E_INSUFFICIENT_BUFFER = -8,
    NC_E_LOAD_FAILED = -9,
    NC_E_OUT_OF_MEMORY = -10,
    NC_E_BUSY = -11,
    NC_E_CLOSED = -13,
    NC_E_DROPPED = -14
};

typedef struct NcGuid {
    uint32_t data1;
    uint16_t data2;
    uint16_t data3;
    uint8_t data4[8];
} NcGuid;

typedef struct NcAbiDigest {
    /* Null denotes absence. A present pointer names all 32 digest bytes. */
    const uint8_t (*digest)[32];
} NcAbiDigest;

typedef struct NcInterfaceId {
    NcGuid iid;
    NcAbiDigest abi_signature;
} NcInterfaceId;

/* Initializer values for the built-in IUnknown identity. */
#define NC_IUNKNOWN_IID_INIT \
    { UINT32_C(0), UINT16_C(0), UINT16_C(0), { 0xc0, 0, 0, 0, 0, 0, 0, 0x46 } }
/* SHA-256 of "neocogi:intrinsic-abi:NCAU:IUnknown:identity". */
#define NC_IUNKNOWN_ABI_DIGEST_INIT \
    { 0x62, 0x43, 0x9b, 0x83, 0xe7, 0x32, 0x34, 0xb2, \
      0x34, 0x72, 0x1b, 0xe6, 0x3c, 0xa6, 0x67, 0x31, \
      0x9f, 0x1d, 0x84, 0x66, 0xa2, 0x99, 0x09, 0xa0, \
      0x67, 0x19, 0x78, 0x72, 0x78, 0x30, 0x73, 0x4a }

typedef struct IUnknownVTable {
    const NcInterfaceId *interface_id;
} IUnknownVTable;

/* Whole class table supplied at slot zero by each owned implementation. */
typedef struct NcObjectUnknownVTable {
    IUnknownVTable unknown;
    NcGuid type_id;
    const uint8_t *schema;
    size_t schema_len;
} NcObjectUnknownVTable;

/* Receiver address and its exact method table, as supplied by the declared slot. */
typedef struct NcRawInterface {
    void *object;
    const IUnknownVTable *vtable;
} NcRawInterface;

typedef struct NcRawSharedOwner {
    /* A complete transfer moves one strong credit. Copying this record adds none. */
    NcRawInterface view;
} NcRawSharedOwner;

typedef struct NcRawSharedBorrow {
    /* The source keeps its strong credit live during the borrow. */
    NcRawInterface view;
} NcRawSharedBorrow;

typedef struct NcObjectTypeInfo {
    /* Both callbacks receive the original allocation address and must return. */
    void (*destroy_value)(void *object);
    void (*deallocate)(void *object);
    /* Immutable tables with unique IIDs. Slot zero points to the whole class table. */
    const IUnknownVTable *const *interfaces;
    size_t interface_count;
} NcObjectTypeInfo;

typedef struct NcBoxedLifetimeState {
    const NcObjectTypeInfo *type_info;
} NcBoxedLifetimeState;

/* Shared headers are initialized and accessed by the bridge. */
typedef struct NcSharedLifetimeState NcSharedLifetimeState;
typedef struct NcSharedWeakRaw {
    NcSharedLifetimeState *control;
} NcSharedWeakRaw;

typedef struct NcSharedLayout {
    size_t size;
    size_t align;
    size_t payload_offset;
} NcSharedLayout;

/* Test adapters invoke the Rust SDK's lifetime operations. They are linked
 * into the test executable. Status-and-out adapters clear writable outputs
 * on failure. */
NcStatus nc_test_shared_layout(size_t payload_size, size_t payload_align, NcSharedLayout *out);

/* Initializes fresh aligned storage for one strong owner. Finish initializing
 * the payload before publishing. Metadata and its code remain valid through
 * final deallocation. The implementation owns and frees its concrete allocation. */
NcStatus nc_test_shared_init(NcSharedLifetimeState *storage, const NcObjectTypeInfo *permanent_type_info);

/* Nonzero retain adds exactly one strong credit for the same pair. Release
 * consumes one. The resulting diagnostic counts are capped to UINT32_MAX.
 * Incomplete records return zero. Count exhaustion terminates the process. */
uint32_t nc_test_shared_retain(NcRawSharedBorrow borrow);
uint32_t nc_test_shared_release(NcRawSharedOwner owner);

/* Selects a canonical table at the same address without taking a reference. */
NcStatus nc_test_shared_select(NcRawSharedBorrow borrow, const NcInterfaceId *requested, const IUnknownVTable **out);

/* Takes one weak credit. A copied token adds no credit. Weak clone borrows the
 * source. Weak release consumes one credit, with an empty token as a no-op. */
NcStatus nc_test_shared_downgrade(NcRawSharedBorrow borrow, NcSharedWeakRaw *out);
NcStatus nc_test_weak_clone(NcSharedWeakRaw source, NcSharedWeakRaw *out);
void nc_test_weak_release(NcSharedWeakRaw owner);

/* Borrows the weak source. Success transfers an owner on the original
 * allocation. Terminal expiration returns NC_E_DROPPED. */
NcStatus nc_test_weak_upgrade(NcSharedWeakRaw source, const NcInterfaceId *requested, NcRawSharedOwner *out);

#ifdef __cplusplus
}
#endif

#endif
