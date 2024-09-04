pub fn get_segment_key(id: u64, seed: u8, hash: f64) -> usize {
    match seed {
        0 => 0,
        seed => {
            let result = hash / ((id + 1).wrapping_mul(seed.into()) as f64) * 100.0;
            result as usize
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_segment_key_nil_seed() {
        assert_eq!(get_segment_key(1, 0, 12345.0), 0);
    }

    #[test]
    fn test_segment_key_123() {
        assert_eq!(get_segment_key(1, 123, 12345.0), 5018);
    }
}
