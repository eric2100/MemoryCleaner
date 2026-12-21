mod summary;
use summary::available_change;

#[test]
fn small_gain() {
    assert_eq!(available_change(100, 101), "+1 MB");
}

#[test]
fn ordinary_gain() {
    assert_eq!(available_change(512, 780), "+268 MB");
}

#[test]
fn high_baseline() {
    assert_eq!(available_change(u64::MAX - 999, u64::MAX), "+999 MB");
}
