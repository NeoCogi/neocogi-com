#ifndef NC_TEST_SHARED_PROVIDER_H
#define NC_TEST_SHARED_PROVIDER_H

#include "abi_fixture.h"

typedef struct NcLifecycleCounters {
    unsigned destroyed;
    unsigned freed;
} NcLifecycleCounters;

/* C-owned over-aligned payload and its array of interface tables with IUnknown at index zero. */
NcRawSharedOwner nc_c_new_shared(NcLifecycleCounters *counters);

#endif
