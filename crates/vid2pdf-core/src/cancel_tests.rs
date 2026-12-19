use super::*;

#[test]
fn only_a_set_flag_is_cancelled() {
    assert!(!is_cancelled(None));
    assert!(!is_cancelled(Some(&AtomicBool::new(false))));
    assert!(is_cancelled(Some(&AtomicBool::new(true))));
}
