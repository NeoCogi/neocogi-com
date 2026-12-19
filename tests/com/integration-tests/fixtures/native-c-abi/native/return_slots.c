/* Both directions use this independently authored declaration. No native status
 * accompanies the ordinary result, including a negative Status used as data. */
#include "abi_fixture.h"
#include "method_result.h"

typedef struct { uint32_t values[3]; } Fixed;
typedef struct {
    int64_t tag;
    union { uint8_t none; uint32_t some; } payload;
} Optional;
DECLARE_RESULT(Nested, U32Result);

typedef struct {
    IUnknownVTable unknown;
    void (*mark)(void *, uint64_t, uint64_t, uint8_t *, uint64_t *);
    void (*negative)(void *, NcStatus *);
    void (*fixed)(void *, Fixed *);
    void (*optional)(void *, uint32_t, Optional *);
    void (*nested)(void *, uint32_t, Nested *);
    void (*command)(void *, uint32_t, UnitResult *);
} ReturnSlots;

/* The Rust provider reports a successful prefix even with no return slot. */
int nc_c_test_return_slots(void *object, const ReturnSlots *table, size_t size,
                           size_t alignment, size_t payload, size_t nested_payload) {
    if (sizeof(Nested) != size || _Alignof(Nested) != alignment ||
        offsetof(Nested, payload) != payload ||
        offsetof(Nested, payload.ok.payload) != nested_payload) return 1;
    uint8_t output[2] = {0, 0};
    uint64_t written = UINT64_MAX;
    table->mark(object, 0, 2, output, &written);
    if (written != 1 || output[0] != 41 || output[1] != 0) return 2;
    NcStatus status;
    table->negative(object, &status);
    if (status != NC_E_BUSY) return 3;
    Fixed fixed;
    table->fixed(object, &fixed);
    if (fixed.values[0] != 11 || fixed.values[1] != 12 || fixed.values[2] != 13) return 4;
    Optional option;
    table->optional(object, 0, &option);
    if (option.tag != 0) return 5;
    table->optional(object, 1, &option);
    if (option.tag != 1 || option.payload.some != 52) return 6;
    Nested nested;
    table->nested(object, 0, &nested);
    if (nested.tag != 0 || nested.payload.ok.tag != 0 || nested.payload.ok.payload.ok != 63) return 7;
    table->nested(object, 1, &nested);
    if (nested.tag != 0 || nested.payload.ok.tag != 1 || nested.payload.ok.payload.err != NC_E_BUSY) return 8;
    table->nested(object, 2, &nested);
    if (nested.tag != 1 || nested.payload.err != NC_E_CLOSED) return 9;
    UnitResult command;
    table->command(object, 0, &command);
    if (command.tag != 0 || command.payload.ok != 0) return 10;
    table->command(object, 1, &command);
    if (command.tag != 1 || command.payload.err != NC_OK) return 11;
    return 0;
}

/* Different payloads in this direction expose accidental Rust dispatch. */
void nc_c_mark(void *object, uint64_t offset, uint64_t capacity, uint8_t *output, uint64_t *written) {
    (void)object;
    (void)offset;
    if (capacity) output[0] = 42;
    *written = capacity ? 1 : 0;
}

void nc_c_negative(void *object, NcStatus *out) {
    (void)object;
    *out = NC_E_CLOSED;
}

void nc_c_fixed(void *object, Fixed *out) {
    (void)object;
    *out = (Fixed){{21, 22, 23}};
}

void nc_c_optional(void *object, uint32_t mode, Optional *out) {
    (void)object;
    out->tag = mode ? 1 : 0;
    if (mode) out->payload.some = 53;
    else out->payload.none = 0;
}

/* The inner error is ordinary data. Only the outer tag gates completion. */
void nc_c_nested(void *object, uint32_t mode, Nested *out) {
    (void)object;
    out->tag = mode == 2 ? 1 : 0;
    if (out->tag == 1) {
        out->payload.err = NC_E_BUSY;
    } else if (mode == 1) {
        out->payload.ok.tag = 1;
        out->payload.ok.payload.err = NC_E_CLOSED;
    } else {
        out->payload.ok.tag = 0;
        out->payload.ok.payload.ok = 64;
    }
}

void nc_c_command(void *object, uint32_t mode, UnitResult *out) {
    (void)object;
    out->tag = mode ? 1 : 0;
    if (mode) out->payload.err = NC_OK;
    else out->payload.ok = 0;
}
