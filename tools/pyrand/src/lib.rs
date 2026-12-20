//! The random draws of Python's `random` module and of NumPy's legacy `RandomState` (which pandas'
//! `DataFrame.sample(random_state=seed)` uses), reproduced exactly from the same seeds.

/// The Mersenne Twister both libraries use.
struct Mt19937 {
    state: [u32; 624],
    index: usize,
}

impl Mt19937 {
    /// `init_genrand`.
    fn from_u32(seed: u32) -> Self {
        let mut state = [0u32; 624];
        state[0] = seed;
        for i in 1..624 {
            state[i] = 1_812_433_253u32
                .wrapping_mul(state[i - 1] ^ (state[i - 1] >> 30))
                .wrapping_add(i as u32);
        }
        Mt19937 { state, index: 624 }
    }

    /// `init_by_array`.
    fn from_key(key: &[u32]) -> Self {
        let mut mt = Mt19937::from_u32(19_650_218);
        let s = &mut mt.state;
        let (mut i, mut j) = (1usize, 0usize);
        for _ in 0..624.max(key.len()) {
            s[i] = (s[i] ^ (s[i - 1] ^ (s[i - 1] >> 30)).wrapping_mul(1_664_525))
                .wrapping_add(key[j])
                .wrapping_add(j as u32);
            i += 1;
            j += 1;
            if i >= 624 {
                s[0] = s[623];
                i = 1;
            }
            if j >= key.len() {
                j = 0;
            }
        }
        for _ in 0..623 {
            s[i] = (s[i] ^ (s[i - 1] ^ (s[i - 1] >> 30)).wrapping_mul(1_566_083_941)).wrapping_sub(i as u32);
            i += 1;
            if i >= 624 {
                s[0] = s[623];
                i = 1;
            }
        }
        s[0] = 0x8000_0000;
        mt
    }

    /// `genrand_uint32`.
    fn next_u32(&mut self) -> u32 {
        if self.index >= 624 {
            for k in 0..624 {
                let y = (self.state[k] & 0x8000_0000) | (self.state[(k + 1) % 624] & 0x7fff_ffff);
                let mut v = self.state[(k + 397) % 624] ^ (y >> 1);
                if y & 1 != 0 {
                    v ^= 0x9908_b0df;
                }
                self.state[k] = v;
            }
            self.index = 0;
        }
        let mut y = self.state[self.index];
        self.index += 1;
        y ^= y >> 11;
        y ^= (y << 7) & 0x9d2c_5680;
        y ^= (y << 15) & 0xefc6_0000;
        y ^ (y >> 18)
    }
}

/// Python's `random.Random`, seeded with a non-negative integer that fits in 32 bits.
pub struct PyRandom(Mt19937);

impl PyRandom {
    /// `random.seed(seed)`: the integer's 32-bit words feed `init_by_array`.
    pub fn new(seed: u32) -> Self {
        PyRandom(Mt19937::from_key(&[seed]))
    }

    /// `getrandbits(k)` for `0 < k <= 32`.
    fn getrandbits(&mut self, k: u32) -> u32 {
        self.0.next_u32() >> (32 - k)
    }

    /// `_randbelow(n)`: rejection sampling with `getrandbits(n.bit_length())`.
    fn randbelow(&mut self, n: usize) -> usize {
        assert!(
            n > 0 && n <= u32::MAX as usize,
            "randbelow is only needed for 32-bit ranges"
        );
        let k = usize::BITS - n.leading_zeros();
        loop {
            let r = self.getrandbits(k) as usize;
            if r < n {
                return r;
            }
        }
    }

    /// `random.choice(seq)`.
    pub fn choice<'a, T>(&mut self, seq: &'a [T]) -> &'a T {
        &seq[self.randbelow(seq.len())]
    }

    /// `random.shuffle(x)`.
    pub fn shuffle<T>(&mut self, x: &mut [T]) {
        for i in (1..x.len()).rev() {
            let j = self.randbelow(i + 1);
            x.swap(i, j);
        }
    }

    /// `random.sample(population, k)`, both of CPython's branches.
    pub fn sample<T: Clone>(&mut self, population: &[T], k: usize) -> Vec<T> {
        let n = population.len();
        assert!(k <= n, "sample larger than population");
        let mut setsize = 21usize;
        if k > 5 {
            setsize += 4usize.pow(((k * 3) as f64).log(4.0).ceil() as u32);
        }
        let mut result = Vec::with_capacity(k);
        if n <= setsize {
            let mut pool = population.to_vec();
            for i in 0..k {
                let j = self.randbelow(n - i);
                result.push(pool[j].clone());
                pool[j] = pool[n - i - 1].clone();
            }
        } else {
            let mut selected = std::collections::HashSet::new();
            for _ in 0..k {
                let mut j = self.randbelow(n);
                while selected.contains(&j) {
                    j = self.randbelow(n);
                }
                selected.insert(j);
                result.push(population[j].clone());
            }
        }
        result
    }
}

/// NumPy's legacy `RandomState(seed)`.
pub struct NumpyRandomState(Mt19937);

impl NumpyRandomState {
    pub fn new(seed: u32) -> Self {
        NumpyRandomState(Mt19937::from_u32(seed))
    }

    /// `random_interval(max)`: a value in `0..=max` by masked rejection.
    fn interval(&mut self, max: u64) -> u64 {
        if max == 0 {
            return 0;
        }
        let mut mask = max;
        for shift in [1, 2, 4, 8, 16, 32] {
            mask |= mask >> shift;
        }
        assert!(max <= u32::MAX as u64, "only 32-bit intervals are needed");
        loop {
            let value = self.0.next_u32() as u64 & mask;
            if value <= max {
                return value;
            }
        }
    }

    /// `permutation(n)`: the Fisher-Yates shuffle of `0..n` that `RandomState.shuffle` does.
    pub fn permutation(&mut self, n: usize) -> Vec<usize> {
        let mut v: Vec<usize> = (0..n).collect();
        for i in (1..n).rev() {
            let j = self.interval(i as u64) as usize;
            v.swap(i, j);
        }
        v
    }
}

/// The row order of pandas' `df.sample(n=size, random_state=seed)` on `len` rows (`frac=1` is `size = len`):
/// `RandomState(seed).choice(len, size, replace=False)`, which is the first `size` of a permutation.
pub fn pandas_sample(len: usize, size: usize, seed: u32) -> Vec<usize> {
    let mut perm = NumpyRandomState::new(seed).permutation(len);
    perm.truncate(size);
    perm
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn python_random_choice() {
        // python -c "import random; random.seed(7); print([random.choice(range(10)) for _ in range(8)])"
        let mut r = PyRandom::new(7);
        let v: Vec<u32> = (0..10).collect();
        let got: Vec<u32> = (0..8).map(|_| *r.choice(&v)).collect();
        assert_eq!(got, [5, 2, 6, 0, 1, 8, 1, 5]);
    }

    #[test]
    fn python_shuffle_and_sample() {
        // python -c "import random; r=random.Random(11); x=list(range(10)); r.shuffle(x); print(x)"
        let mut r = PyRandom::new(11);
        let mut x: Vec<u32> = (0..10).collect();
        r.shuffle(&mut x);
        assert_eq!(x, [2, 6, 0, 1, 5, 4, 3, 9, 8, 7]);
        // python -c "import random; print(random.Random(13).sample(range(50), 6))"
        let pop: Vec<u32> = (0..50).collect();
        assert_eq!(PyRandom::new(13).sample(&pop, 6), [16, 18, 43, 47, 11, 41]);
        // python -c "import random; print(random.Random(3).sample(range(500), 15))" (the set branch)
        let pop: Vec<u32> = (0..500).collect();
        assert_eq!(
            PyRandom::new(3).sample(&pop, 15),
            [121, 303, 278, 66, 189, 468, 309, 242, 320, 297, 33, 310, 6, 465, 428]
        );
    }

    #[test]
    fn numpy_permutation() {
        // python -c "import numpy as np; print(list(np.random.RandomState(7).permutation(10)))"
        assert_eq!(NumpyRandomState::new(7).permutation(10), [8, 5, 0, 2, 1, 9, 7, 3, 6, 4]);
        // pandas: df.sample(n=10, random_state=7) on 100 rows
        assert_eq!(pandas_sample(100, 10, 7), [37, 26, 78, 91, 49, 15, 93, 71, 86, 22]);
    }
}
