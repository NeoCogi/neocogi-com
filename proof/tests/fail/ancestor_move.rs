//! A receiver-bound child borrow prevents destruction of the owning ancestor.
//! See `owner_action_requires_idle` in `proof/ComProof/Boxed.lean`.

fn discard_ancestor() {
    let panel = Box::new(Some(Box::new(42)));
    let child = panel.as_deref().unwrap();
    drop(panel); // ERROR E0505
    assert_eq!(*child, 42);
}
