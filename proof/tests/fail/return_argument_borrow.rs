//! An argument cannot back a reference promised for the lifetime of the receiver.

struct Inspector;

impl Inspector {
    fn inspect(&self, input: &mut u32) -> &u32 {
        input // ERROR lifetime may not live long enough
    }
}
