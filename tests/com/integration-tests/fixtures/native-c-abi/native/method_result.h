/* Independent C spelling of the method-root ComResult<W, Status> wire.
 * Inspect the tag only after native success. Only tag zero publishes counts. */
#ifndef NC_TEST_METHOD_RESULT_H
#define NC_TEST_METHOD_RESULT_H
#include <stdint.h>

#define DECLARE_RESULT(Name, Wire) \
    typedef struct { int64_t tag; union { Wire ok; int32_t err; } payload; } Name

DECLARE_RESULT(UnitResult, uint8_t);
DECLARE_RESULT(U32Result, uint32_t);
DECLARE_RESULT(U64Result, uint64_t);
DECLARE_RESULT(I32Result, int32_t);
#endif
