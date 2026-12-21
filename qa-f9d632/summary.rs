/// Format the change in available memory. Both arguments are in MB.
pub fn available_change(before: u64, after: u64) -> String {
    let gain = after.saturating_sub(before);
    format!("+{gain} MB")
}
