//! A worker that uses a callback reference must be scoped inside that callback.

fn with_child<R>(callback: impl for<'borrow> FnOnce(&'borrow mut u32) -> R) -> R {
    callback(&mut 42)
}

fn start_in_outer_scope() {
    std::thread::scope(|outer| {
        with_child(|child| {
            outer.spawn(move || *child += 1).join().unwrap(); // ERROR E0521
        });
    });
}
