//! The built-in pseudo-random number generator (spec/10 rule 1).

use std::collections::hash_map::RandomState;
use std::hash::{BuildHasher, Hasher};

/// A small, fast, seedable pseudo-random number generator (SplitMix64).
///
/// The same seed yields the same sequence on every platform and in every
/// process (spec/10 rule 2), which is what makes generated fixtures
/// reproducible. It is **not** cryptographically secure.
///
/// ```
/// use ucum_fake::Rng;
///
/// let mut a = Rng::new(1);
/// let mut b = Rng::new(1);
/// assert_eq!(a.next_u64(), b.next_u64());
///
/// let die = a.range_i32(1, 6);
/// assert!((1..=6).contains(&die));
///
/// let x = a.unit_f64();
/// assert!((0.0..1.0).contains(&x));
/// ```
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct Rng {
    state: u64,
}

/// SplitMix64's increment, the golden-ratio constant.
const GAMMA: u64 = 0x9E37_79B9_7F4A_7C15;

impl Rng {
    /// A generator whose sequence is fixed by `seed`.
    pub const fn new(seed: u64) -> Rng {
        Rng { state: seed }
    }

    /// A generator seeded from the process's hash randomness and the clock,
    /// so each run differs. Use [`Rng::new`] when you need to reproduce a run.
    pub fn from_entropy() -> Rng {
        let mut hasher = RandomState::new().build_hasher();
        if let Ok(elapsed) = std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH) {
            hasher.write_u128(elapsed.as_nanos());
        }
        hasher.write_u32(std::process::id());
        Rng::new(hasher.finish())
    }

    /// The next 64 random bits.
    pub fn next_u64(&mut self) -> u64 {
        self.state = self.state.wrapping_add(GAMMA);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    /// A uniform integer in `0..n`, without modulo bias; `0` when `n` is 0.
    ///
    /// ```
    /// let mut rng = ucum_fake::Rng::new(3);
    /// assert!(rng.below(10) < 10);
    /// assert_eq!(rng.below(0), 0);
    /// ```
    pub fn below(&mut self, n: u64) -> u64 {
        if n == 0 {
            return 0;
        }
        // Lemire's multiply-and-reject: the high half of x * n is uniform in
        // 0..n once low halves below (2^64 - n) mod n are rejected.
        let threshold = n.wrapping_neg() % n;
        loop {
            let product = u128::from(self.next_u64()) * u128::from(n);
            let low = u64::try_from(product & u128::from(u64::MAX)).unwrap_or(u64::MAX);
            if low >= threshold {
                return u64::try_from(product >> 64).unwrap_or(0);
            }
        }
    }

    /// A uniform index into a slice of length `len`; `0` when `len` is 0.
    pub fn index(&mut self, len: usize) -> usize {
        let n = u64::try_from(len).unwrap_or(u64::MAX);
        usize::try_from(self.below(n)).unwrap_or(0)
    }

    /// A uniform integer in `low..=high`; `low` when `high < low`.
    pub fn range_i32(&mut self, low: i32, high: i32) -> i32 {
        if high <= low {
            return low;
        }
        let span = i64::from(high) - i64::from(low) + 1;
        let offset = self.below(u64::try_from(span).unwrap_or(1));
        let value = i64::from(low) + i64::try_from(offset).unwrap_or(0);
        i32::try_from(value).unwrap_or(low)
    }

    /// A uniform float in `[0, 1)` with 52 random bits.
    pub fn unit_f64(&mut self) -> f64 {
        // Put 52 random bits in the mantissa of a float in [1, 2), then shift.
        f64::from_bits(0x3FF0_0000_0000_0000 | (self.next_u64() >> 12)) - 1.0
    }

    /// `true` with probability `p` (clamped to `[0, 1]`).
    pub fn chance(&mut self, p: f64) -> bool {
        self.unit_f64() < p
    }

    /// A uniformly chosen element, or `None` for an empty slice.
    ///
    /// ```
    /// let mut rng = ucum_fake::Rng::new(9);
    /// assert!(["m", "g", "s"].contains(rng.choose(&["m", "g", "s"]).unwrap()));
    /// assert_eq!(rng.choose::<u8>(&[]), None);
    /// ```
    pub fn choose<'a, T>(&mut self, items: &'a [T]) -> Option<&'a T> {
        if items.is_empty() {
            return None;
        }
        let i = self.index(items.len());
        items.get(i)
    }
}

impl Default for Rng {
    /// The same as [`Rng::from_entropy`].
    fn default() -> Self {
        Rng::from_entropy()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn splitmix64_reference_values() {
        // From the reference implementation seeded with 0.
        let mut rng = Rng::new(0);
        assert_eq!(rng.next_u64(), 0xE220_A839_7B1D_CDAF);
        assert_eq!(rng.next_u64(), 0x6E78_9E6A_A1B9_65F4);
        assert_eq!(rng.next_u64(), 0x06C4_5D18_8009_454F);
    }

    #[test]
    fn bounded_helpers_stay_in_range() {
        let mut rng = Rng::new(5);
        for _ in 0..10_000 {
            assert!(rng.below(7) < 7);
            // Almost half the initial draws must be rejected at this bound.
            let bound = (1_u64 << 63) + 1;
            assert!(rng.below(bound) < bound);
            assert!((-3..=3).contains(&rng.range_i32(-3, 3)));
            let x = rng.unit_f64();
            assert!((0.0..1.0).contains(&x));
        }
        let mut seen = [false; 7];
        for _ in 0..1_000 {
            let i = usize::try_from(rng.range_i32(-3, 3) + 3).unwrap();
            seen[i] = true;
        }
        assert_eq!(seen, [true; 7]);
        assert_eq!(rng.range_i32(4, 4), 4);
        assert_eq!(rng.range_i32(4, 1), 4);
        assert_eq!(rng.index(0), 0);
        assert!(!rng.chance(0.0));
        assert!(rng.chance(1.0));
        assert_eq!(rng.range_i32(i32::MIN, i32::MIN), i32::MIN);
        let full = rng.range_i32(i32::MIN, i32::MAX);
        assert!((i32::MIN..=i32::MAX).contains(&full));
    }

    #[test]
    fn below_is_roughly_uniform() {
        let mut rng = Rng::new(11);
        let mut counts = [0u32; 6];
        for _ in 0..60_000 {
            counts[rng.index(6)] += 1;
        }
        for count in counts {
            assert!((9_000..11_000).contains(&count), "{counts:?}");
        }
    }

    #[test]
    fn entropy_seeds_differ() {
        let a = Rng::from_entropy().next_u64();
        let b = Rng::default().next_u64();
        assert_ne!(a, b);
    }
}
