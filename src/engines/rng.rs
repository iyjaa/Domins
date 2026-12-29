//! Small seeded random generator.
//!
//! A small xorshift64* generator, so that runs can be repeated from a seed and no
//! extra dependency is needed. It is not suitable for security.
//!
//! ```
//! use domins::rng::Rng;
//!
//! let (mut a, mut b) = (Rng::new(7), Rng::new(7));
//! assert_eq!(a.next_u64(), b.next_u64());
//! assert!(a.below(6) < 6);
//! ```

/// Simple xorshift64* pseudorandom generator. Suitable for simulations, not security.
pub struct Rng(u64);

impl Rng {
    /// Creates a generator. The same seed gives the same sequence.
    pub fn new(seed: u64) -> Rng {
        // A zero seed causes xorshift to get stuck, so replace it.
        Rng(if seed == 0 {
            0x9E37_79B9_7F4A_7C15
        } else {
            seed
        })
    }

    /// Returns the next 64-bit number.
    pub fn next_u64(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }

    /// Returns a random number from 0 to n-1. Returns 0 when n = 0.
    pub fn below(&mut self, n: usize) -> usize {
        if n == 0 {
            return 0;
        }
        (self.next_u64() % n as u64) as usize
    }

    /// Shuffles a slice in place (Fisher-Yates).
    pub fn shuffle<T>(&mut self, items: &mut [T]) {
        for i in (1..items.len()).rev() {
            let j = self.below(i + 1);
            items.swap(i, j);
        }
    }
}

/// Returns a time-based seed so each session differs.
pub fn time_seed() -> u64 {
    use std::time::{SystemTime, UNIX_EPOCH};
    match SystemTime::now().duration_since(UNIX_EPOCH) {
        Ok(d) => d.as_nanos() as u64,
        Err(_) => 0x1234_5678_9ABC_DEF1,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn same_seed_produces_same_sequence() {
        let mut a = Rng::new(42);
        let mut b = Rng::new(42);
        for _ in 0..10 {
            assert_eq!(a.next_u64(), b.next_u64());
        }
    }

    #[test]
    fn below_is_always_in_range() {
        let mut r = Rng::new(1);
        for _ in 0..1000 {
            assert!(r.below(7) < 7);
        }
        assert_eq!(r.below(0), 0);
    }

    #[test]
    fn shuffle_preserves_contents() {
        let mut r = Rng::new(5);
        let mut v: Vec<u32> = (0..28).collect();
        r.shuffle(&mut v);
        v.sort();
        assert_eq!(v, (0..28).collect::<Vec<u32>>());
    }
}
