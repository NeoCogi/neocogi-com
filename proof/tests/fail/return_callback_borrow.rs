//! A reference scoped to a callback cannot escape in its return value.

fn with_child<R>(callback: impl for<'borrow> FnOnce(&'borrow mut u32) -> R) -> R {
    callback(&mut 42)
}

fn escape() -> &'static mut u32 {
    with_child(|child| child) // ERROR lifetime may not live long enough
}
