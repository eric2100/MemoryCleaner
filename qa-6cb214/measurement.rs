/// Return the increase in available physical memory, in bytes.
pub fn reclaimed_bytes(before: u64, after: u64) -> u64 {
    after.saturating_sub(before)
}
