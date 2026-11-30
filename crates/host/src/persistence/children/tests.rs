//! Ownership and exact layout checks through the real persistence-list interfaces.

use super::*;

#[test]
fn child_list_layout_matches_the_restore_allocation_probe() {
    use core::alloc::Layout;

    assert_eq!(
        Layout::new::<__ComSharedInner<Children>>(),
        Layout::new::<__ComSharedInner<Vec<ComArc<IUnknown>>>>()
    );
}

#[test]
fn final_list_release_drops_descendants_while_weak_observers_keep_the_header() {
    let child = create(Vec::new()).unwrap();
    let observed_child = child.downgrade();
    let parent = create(vec![child.query::<IUnknown>().unwrap()]).unwrap();
    let clone = parent.clone();
    let identity = parent.query::<IUnknown>().unwrap();
    let observed_list = identity.downgrade();
    assert!(observed_list.same_object(&parent.downgrade()));

    drop(child);
    assert!(observed_child.upgrade().unwrap().is_some());
    let acquired_child = parent.get(0).unwrap();
    assert!(observed_child.same_object(&acquired_child.downgrade()));
    drop(parent);
    drop(clone);
    assert!(observed_child.upgrade().unwrap().is_some());
    let promoted = observed_list.query::<IObjectChildrenAbi>().unwrap().upgrade().unwrap().unwrap();
    assert_eq!(promoted.count().unwrap(), 1);
    drop(promoted);

    // The acquired child owns an independent credit through list destruction.
    drop(identity);
    assert!(observed_list.upgrade().unwrap().is_none());
    assert!(observed_child.upgrade().unwrap().is_some());
    drop(acquired_child);
    assert!(observed_child.upgrade().unwrap().is_none());

    // The expired list still provides its exact catalog under weak ownership.
    let expired_list = observed_list.query::<IObjectChildrenAbi>().unwrap();
    assert!(expired_list.same_object(&observed_list));
    drop(observed_list);
    assert!(expired_list.upgrade().unwrap().is_none());
}
