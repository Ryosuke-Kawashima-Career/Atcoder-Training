use std::io::{self, Read};
use std::time::Instant;

// Principle A50 - Heuristic 3
// Given a 100x100 target altitude matrix A, output at most Q = 1000 operations (X, Y, H)
// where each adds max(0, H - |x - X| - |y - Y|) to cell (y, x), minimizing sum |A[y][x] - B[y][x]|.
const N: usize = 100;
const MAX_Q: usize = 1000;
const MAX_H: i64 = 100;
const TIME_LIMIT_MS: u64 = 1900;

struct XorShift64 {
    state: u64,
}

impl XorShift64 {
    fn new(seed: u64) -> Self {
        assert!(seed != 0, "seed must be non-zero");
        Self { state: seed }
    }

    #[inline]
    fn next_u64(&mut self) -> u64 {
        let mut x = self.state;
        x ^= x << 13;
        x ^= x >> 7;
        x ^= x << 17;
        self.state = x;
        x
    }

    #[inline]
    fn gen_range(&mut self, n: usize) -> usize {
        ((self.next_u64() as u128 * n as u128) >> 64) as usize
    }

    /// Random i64 in [lo, hi] (inclusive)
    #[inline]
    fn gen_i64(&mut self, lo: i64, hi: i64) -> i64 {
        lo + self.gen_range((hi - lo + 1) as usize) as i64
    }
}

struct Reader {
    input: Vec<u8>,
    index: usize,
}

impl Reader {
    fn new() -> Self {
        let mut input = String::new();
        io::stdin().read_to_string(&mut input).unwrap();
        Self {
            input: input.into_bytes(),
            index: 0,
        }
    }

    fn next<T: std::str::FromStr>(&mut self) -> T {
        while self.index < self.input.len() && self.input[self.index].is_ascii_whitespace() {
            self.index += 1;
        }
        let start = self.index;
        while self.index < self.input.len() && !self.input[self.index].is_ascii_whitespace() {
            self.index += 1;
        }
        std::str::from_utf8(&self.input[start..self.index])
            .unwrap()
            .parse()
            .ok()
            .unwrap()
    }
}

macro_rules! input {
    ($reader:expr, $name:ident : [[$t:ty; $m:expr]; $n:expr]) => {
        let $name: Vec<Vec<$t>> = (0..$n)
            .map(|_| (0..$m).map(|_| $reader.next()).collect())
            .collect();
    };
}

struct Solver {
    state: Vec<Vec<i64>>,
    target: Vec<Vec<i64>>,
}

impl Solver {
    fn new(a: Vec<Vec<i64>>) -> Self {
        let state = vec![vec![0; N]; N];
        Self { state, target: a }
    }

    /// Total L1 error: sum |state[y][x] - target[y][x]| (smaller is better).
    fn error(&self) -> i64 {
        let mut err = 0;
        for y in 0..N {
            for x in 0..N {
                err += (self.state[y][x] - self.target[y][x]).abs();
            }
        }
        err
    }

    /// Adds sign * max(0, h - |ny - y| - |nx - x|) to the grid and returns
    /// the exact change in total L1 error (after_err - before_err).
    fn add_pyramid(&mut self, y: usize, x: usize, h: i64, sign: i64) -> i64 {
        // Return delta := the improvement in the score (smaller is better)
        let mut delta = 0i64;
        let r = h - 1;
        let y_lo = (y as i64 - r).max(0) as usize;
        let y_hi = (y as i64 + r).min(N as i64 - 1) as usize;
        for ny in y_lo..=y_hi {
            let dy = (ny as i64 - y as i64).abs();
            let rem = r - dy;
            let x_lo = (x as i64 - rem).max(0) as usize;
            let x_hi = (x as i64 + rem).min(N as i64 - 1) as usize;
            for nx in x_lo..=x_hi {
                let dx = (nx as i64 - x as i64).abs();
                let t = self.target[ny][nx];
                let before = self.state[ny][nx];
                let after = before + sign * (h - dy - dx);
                self.state[ny][nx] = after;
                delta += (after - t).abs() - (before - t).abs();
            }
        }
        delta
    }

    /// Build an initial solution of MAX_Q operations using greedy peaks,
    /// filling any unused slots with small height-1 pyramids.
    fn init_greedy(&mut self, rng: &mut XorShift64) -> Vec<(usize, usize, i64)> {
        let mut ops = Vec::with_capacity(MAX_Q);
        for _ in 0..MAX_Q {
            let mut best_diff = 0i64;
            let mut best_y = 0;
            let mut best_x = 0;
            for y in 0..N {
                for x in 0..N {
                    let diff = self.target[y][x] - self.state[y][x];
                    if diff > best_diff {
                        best_diff = diff;
                        best_y = y;
                        best_x = x;
                    }
                }
            }
            let (y, x, h) = if best_diff > 0 {
                (best_y, best_x, best_diff.min(MAX_H))
            } else {
                (rng.gen_range(N), rng.gen_range(N), 1)
            };
            self.add_pyramid(y, x, h, 1);
            ops.push((y, x, h));
        }
        ops
    }

    fn solve(&mut self) -> Vec<(usize, usize, i64)> {
        let timer = Instant::now();
        let mut rng = XorShift64::new(88172645463325252);

        let mut ops = self.init_greedy(&mut rng);
        let mut curr_err = self.error();

        while timer.elapsed().as_millis() < TIME_LIMIT_MS as u128 {
            let delta = self.local_delta_search(&timer, &mut ops, &mut rng);
            curr_err += delta;
            if curr_err == 0 {
                break;
            }
        }

        ops
    }

    fn local_delta_search(
        &mut self,
        timer: &Instant,
        ops: &mut Vec<(usize, usize, i64)>,
        mut rng: &mut XorShift64,
    ) -> i64 {
        // Update the output operation
        let index_to_change: usize = rng.gen_range(MAX_Q);
        let (oy, ox, oh) = ops[index_to_change];
        let elapsed = timer.elapsed().as_millis() as f64 / TIME_LIMIT_MS as f64;
        // Shrink perturbation radius over time for coarse-to-fine tuning.
        let max_dpos = (9.0 * (1.0 - elapsed) + 1.0) as i64;
        let max_dh = (14.0 * (1.0 - elapsed) + 1.0) as i64;
        // New Operation
        let ny = (oy as i64 + rng.gen_i64(-max_dpos, max_dpos)).clamp(0, N as i64 - 1) as usize;
        let nx = (ox as i64 + rng.gen_i64(-max_dpos, max_dpos)).clamp(0, N as i64 - 1) as usize;
        let nh = (oh + rng.gen_i64(-max_dh, max_dh)).clamp(1, MAX_H);

        if ny == oy && nx == ox && nh == oh {
            return 0;
        }

        // Telescoping delta is exact even when old and new diamonds overlap.
        // Deregisterd the current one and switch to the new one
        let d1 = self.add_pyramid(oy, ox, oh, -1);
        let d2 = self.add_pyramid(ny, nx, nh, 1);
        let delta = d1 + d2;
        if delta <= 0 {
            // if the error is decreased, update the operation
            ops[index_to_change] = (ny, nx, nh);
        } else {
            // if the error is increased, revert the move
            self.add_pyramid(ny, nx, nh, -1);
            self.add_pyramid(oy, ox, oh, 1);
        }
        return delta;
    }
}

fn main() {
    let mut reader = Reader::new();
    input!(reader, a: [[i64; N]; N]);
    let mut solver = Solver::new(a);
    let operations = solver.solve();
    println!("{}", operations.len());
    for (y, x, h) in operations {
        println!("{} {} {}", x, y, h);
    }
}
