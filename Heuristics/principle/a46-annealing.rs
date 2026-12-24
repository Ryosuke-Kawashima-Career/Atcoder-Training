use proconio::input;
use std::time::Instant;
// naive climbing hill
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

    /// Random usize in [0, n)
    #[inline]
    fn gen_range(&mut self, n: usize) -> usize {
        (self.next_u64() as usize) % n
    }

    /// Random usize in [0, n] (inclusive)
    #[inline]
    fn gen_inclusive(&mut self, n: usize) -> usize {
        (self.next_u64() as usize) % (n + 1)
    }

    /// Random f64 in [0.0, 1.0) — handy for simulated annealing
    #[inline]
    fn next_f64(&mut self) -> f64 {
        (self.next_u64() >> 11) as f64 * (1.0 / (1u64 << 53) as f64)
    }
    /// Random usize in [0, n) without division
    #[inline]
    fn gen_range_fast(&mut self, n: usize) -> usize {
        ((self.next_u64() as u128 * n as u128) >> 64) as usize
    }
}
struct Solver {
    coord: Vec<(i64, i64)>,
}

impl Solver {
    fn dist(&self, i: usize, j: usize) -> f64 {
        let dx = (self.coord[i].0 - self.coord[j].0) as f64;
        let dy = (self.coord[i].1 - self.coord[j].1) as f64;
        (dx * dx + dy * dy).sqrt()
    }

    fn solve(&self) -> Vec<usize> {
        let timer: Instant = Instant::now();
        let mut best: Vec<usize> = self.greedy();
        let mut best_score: f64 = self.score(&best);
        let mut rng: XorShift64 = XorShift64::new(2);
        while timer.elapsed().as_millis() < 900 {
            let temperature: usize = timer.elapsed().as_millis() as usize;
            self.local_search(&mut best, &mut best_score, &mut rng, temperature);
        }
        best
    }

    fn score(&self, vertices: &[usize]) -> f64 {
        vertices.windows(2).map(|w| self.dist(w[0], w[1])).sum()
    }

    fn adoption_rate(&self, temperature: usize, old_dist: f64, new_dist: f64) -> f64 {
        (2.718281828459045_f64).powf((old_dist - new_dist) / temperature as f64)
    }

    fn local_search(
        &self,
        best: &mut [usize],
        best_score: &mut f64,
        rng: &mut XorShift64,
        temperature: usize,
    ) {
        let n: usize = best.len();
        let mut a: usize = rng.gen_range(n - 2) + 1;
        let mut b: usize = rng.gen_range(n - 2) + 1;
        while a == b {
            b = rng.gen_range(n - 2) + 1;
        }
        if a > b {
            std::mem::swap(&mut a, &mut b);
        }
        let old_dist = self.dist(best[a - 1], best[a]) + self.dist(best[b], best[b + 1]);
        let new_dist = self.dist(best[a - 1], best[b]) + self.dist(best[a], best[b + 1]);

        if rng.gen_range(1_000_000_usize)
            < (self.adoption_rate(temperature, old_dist, new_dist) * 1_000_000.0_f64) as usize
        {
            best[a..=b].reverse();
            *best_score += new_dist - old_dist;
        }
    }

    fn greedy(&self) -> Vec<usize> {
        let mut vertices: Vec<usize> = Vec::new();
        let mut used: Vec<bool> = vec![false; self.coord.len()];
        vertices.push(0);
        used[0] = true;
        let mut curr_x = self.coord[0].0;
        let mut curr_y = self.coord[0].1;
        let n = self.coord.len();

        for _ in 0..n - 1 {
            let mut best_idx: usize = 0;
            let mut best_dist: i64 = i64::MAX;
            for j in 0..n {
                if used[j] {
                    continue;
                }
                let dist: i64 = (curr_x - self.coord[j].0) * (curr_x - self.coord[j].0)
                    + (curr_y - self.coord[j].1) * (curr_y - self.coord[j].1);
                if dist < best_dist {
                    best_dist = dist;
                    best_idx = j;
                }
            }
            vertices.push(best_idx);
            used[best_idx] = true;
            curr_x = self.coord[best_idx].0;
            curr_y = self.coord[best_idx].1;
        }

        vertices.push(0);
        return vertices;
    }
}

fn main() {
    input! {n: usize, xy: [(i64, i64); n]}
    let solver = Solver { coord: xy };
    let cities: Vec<usize> = solver.solve();
    for &city in cities.iter() {
        println!("{}", city + 1);
    }
}
