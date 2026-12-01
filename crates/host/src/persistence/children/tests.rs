//! Exercise the list loan and child ownership through the actual method table.

use super::*;

#[test]
fn empty_list_is_a_live_loan() {
    let adapter = Children { values: &[] };
    let list = adapter.as_com_ref();
    assert_eq!(list.count(), Ok(0));
    assert_eq!(list.get(0).unwrap_err(), NC_E_OUT_OF_RANGE);
}

#[test]
fn acquired_child_outlives_the_list_and_frame() {
    let child = neocogi_com_sdk::NcString::from_utf8_str("child").query::<IUnknown>().unwrap();
    let observer = child.downgrade();
    let acquired = {
        let frame = [child];
        let list = Children { values: &frame };
        let loan = list.as_com_ref();
        assert_eq!(loan.count(), Ok(1));
        assert_eq!(loan.get(1).unwrap_err(), NC_E_OUT_OF_RANGE);
        loan.get(0).unwrap()
    };
    assert!(observer.same_object(&acquired.downgrade()));
    assert!(observer.upgrade().unwrap().is_some());
    drop(acquired);
    assert!(observer.upgrade().unwrap().is_none());
}
