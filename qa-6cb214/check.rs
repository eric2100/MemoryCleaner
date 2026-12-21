mod measurement;
use measurement::reclaimed_bytes;

#[test]
fn more_available() {
    assert_eq!(reclaimed_bytes(127, 2048), 1921);
}

#[test]
fn unchanged() {
    assert_eq!(reclaimed_bytes(100, 100), 0);
}

#[test]
fn less_available() {
    assert_eq!(reclaimed_bytes(2048, 127), 0);
}

#[test]
fn full_range() {
    assert_eq!(reclaimed_bytes(0, u64::MAX), u64::MAX);
    assert_eq!(reclaimed_bytes(u64::MAX, 0), 0);
}
