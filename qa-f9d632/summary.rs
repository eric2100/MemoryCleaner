/// Format the change in available memory. Both arguments are in MB.
pub fn available_change(before: u64, after: u64) -> String {
    if after <= before {
        return "可用記憶體未增加".to_string();
    }

    let gain = after - before;
    if gain < 1024 {
        format!("+{gain} MB")
    } else {
        format!("+{:.2} GB", gain as f64 / 1024.0)
    }
}

#[cfg(test)]
mod tests {
    use super::available_change;

    #[test]
    fn formats_available_memory_change() {
        assert_eq!(available_change(4096, 4096), "可用記憶體未增加");
        assert_eq!(available_change(4096, 3072), "可用記憶體未增加");
        assert_eq!(available_change(4096, 5119), "+1023 MB");
        assert_eq!(available_change(4096, 5120), "+1.00 GB");
        assert_eq!(available_change(4096, 5632), "+1.50 GB");
    }
}
