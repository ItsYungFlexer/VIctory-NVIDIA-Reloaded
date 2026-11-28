//! Bounded checks for a placed texture whose descriptor was reused elsewhere.
//! A mismatch rejects the old image. Missing data is inconclusive and preserves
//! the existing retention policy, avoiding a global black/grey fallback.

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(super) enum Comparison {
    SampledEqual,
    Different,
    Inconclusive,
}

pub(super) fn retain(legacy: bool, comparison: Comparison) -> bool {
    legacy && comparison != Comparison::Different
}

/// At most 12 KiB per texture, no heap allocation. Small textures are compared
/// completely; larger ones are sampled at the beginning, middle and end.
/// Equal samples are a heuristic, not proof that the full textures are equal.
pub(super) fn compare(a: u64, b: u64, bytes: u64, mut read: impl FnMut(u64, &mut [u8]) -> bool) -> Comparison {
    const CHUNK: u64 = 4096;
    if a == 0 || b == 0 || bytes == 0 || a.checked_add(bytes).is_none() || b.checked_add(bytes).is_none() {
        return Comparison::Inconclusive;
    }
    let small = bytes <= 3 * CHUNK;
    let count = if small { bytes.div_ceil(CHUNK) as usize } else { 3 };
    let mut left = [0u8; CHUNK as usize];
    let mut right = [0u8; CHUNK as usize];
    for i in 0..count {
        let offset = if small { i as u64 * CHUNK } else { [0, (bytes - CHUNK) / 2, bytes - CHUNK][i] };
        let len = (bytes - offset).min(CHUNK) as usize;
        // The full ranges were checked above, so these additions cannot wrap.
        if !read(a + offset, &mut left[..len]) || !read(b + offset, &mut right[..len]) {
            return Comparison::Inconclusive;
        }
        if left[..len] != right[..len] {
            return Comparison::Different;
        }
    }
    Comparison::SampledEqual
}

#[cfg(test)]
mod tests {
    use super::*;

    fn check(a: &[u8], b: &[u8]) -> Comparison {
        compare(0x100000, 0x200000, a.len() as u64, |at, out| {
            let (data, base) = if at >= 0x200000 { (b, 0x200000) } else { (a, 0x100000) };
            let start = (at - base) as usize;
            if let Some(src) = data.get(start..start + out.len()) { out.copy_from_slice(src); true } else { false }
        })
    }

    #[test]
    fn exact_moves_keep_the_fallback_and_changes_at_each_sample_are_rejected() {
        let a: Vec<u8> = (0..65536).map(|i| (i * 31 + i / 4096) as u8).collect();
        assert_eq!(check(&a, &a), Comparison::SampledEqual);
        for index in [0, 32768, 65535] {
            let mut b = a.clone(); b[index] ^= 1;
            assert_eq!(check(&a, &b), Comparison::Different, "offset {index}");
        }
        let mut b = a.clone(); b[16000] ^= 1;
        assert_eq!(check(&a, &b), Comparison::SampledEqual, "unsampled data is not claimed to be verified");
    }

    #[test]
    fn small_textures_are_checked_completely_including_the_tail() {
        for len in [1, 4095, 4096, 4097, 8192, 12288] {
            let a = vec![42; len];
            assert_eq!(check(&a, &a), Comparison::SampledEqual);
            let mut b = a.clone(); b[len / 2] ^= 1;
            assert_eq!(check(&a, &b), Comparison::Different, "length {len}");
        }
    }

    #[test]
    fn unreadable_memory_does_not_remove_a_valid_fallback() {
        let result = compare(0x100000, 0x200000, 65536, |_, _| false);
        assert_eq!(result, Comparison::Inconclusive);
        assert!(retain(true, result));
        assert!(!retain(false, result));
        assert!(retain(true, Comparison::SampledEqual));
        assert!(!retain(true, Comparison::Different));
    }

    #[test]
    fn invalid_ranges_never_read_and_large_textures_have_a_fixed_read_budget() {
        for (a, b, len) in [(0, 1, 1), (1, 0, 1), (1, 2, 0), (u64::MAX - 10, 100, 32), (100, u64::MAX, 1)] {
            assert_eq!(compare(a, b, len, |_, _| panic!("invalid range was read")), Comparison::Inconclusive);
        }
        let (mut calls, mut bytes) = (0, 0);
        assert_eq!(compare(0x100000000, 0x200000000, 128 << 20, |_, out| { calls += 1; bytes += out.len(); out.fill(7); true }), Comparison::SampledEqual);
        assert_eq!((calls, bytes), (6, 24 * 1024));
    }
}
