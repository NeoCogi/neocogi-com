//! A receiver borrowed by a worker must outlive the worker's thread scope.

struct Panel(Box<u32>);

impl Panel {
    fn child_mut(&mut self) -> &mut u32 {
        &mut self.0
    }
}

fn start_in_outer_scope() {
    std::thread::scope(|outer| {
        let mut panel = Panel(Box::new(42));
        let child = panel.child_mut(); // ERROR E0597
        outer.spawn(move || *child += 1);
    });
}
