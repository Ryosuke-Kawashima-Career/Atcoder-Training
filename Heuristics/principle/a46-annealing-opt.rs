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
        let mut current: Vec<usize> = self.greedy();
        let mut current_score = self.score(&current);
        let mut best = current.clone();
        let mut best_score: f64 = current_score;
        let mut rng: XorShift64 = XorShift64::new(2);
        const LIMIT: f64 = 0.9;
        const START_TEMP: f64 = 80.0;
        const END_TEMP: f64 = 0.2;
        loop {
            let progress = timer.elapsed().as_secs_f64() / LIMIT;
            if progress >= 1.0 {
                break;
            }
            let temperature = START_TEMP * (END_TEMP / START_TEMP).powf(progress);
            self.local_search(&mut current, &mut current_score, &mut rng, temperature);
            if current_score < best_score {
                best_score = current_score;
                best.clone_from(&current);
            }
        }
        best
    }

    fn or_opt(&self, current: &mut [usize], current_score: &mut f64, rng: &mut XorShift64) {
        // switch vertex idx1..=idx2 to after idx1+1
        let n: usize = current.len();
        let idx1: usize = rng.gen_range(n - 2) + 1;
        let idx2: usize = rng.gen_range(n - idx1 - 1) + idx1 + 1;
        let old_dist: f64 =
            self.dist(idx1 - 1, idx1) + self.dist(idx1, idx + 1) + self.dist(idx2, idx2 + 1);
        let new_dist: f64 =
            self.dist(idx1 - 1, idx1 + 1) + self.dist(idx2, idx1) + self.dist(idx1, idx2 + 1);
        if (new_dist - old_dist) < 0.0 {
            current[idx1..=idx2].reverse();
            *current_score += new_dist - old_dist;
        }
    }

    fn double_bridge(&self, route: &mut Vec<usize>, rng: &mut XorShift64) {
        let n: usize = route.len() - 1;
        // cuts := 4 block boundaries
        let mut cuts = [0usize; 4];
        loop {
            for x in &mut cuts {
                *x = rng.gen_range(n - 1) + 1;
            }
            cuts.sort_unstable();
            if cut.windows(2).all(|w| w[1] - w[0] >= 2) {
                break;
            }
        }
        let [a, b, c, d] = cuts;
        let mut next = Vec::with_capacity(n);
        next.extend_from_slice(&route[..a]);
        next.extend_from_slice(&route[c..d]);
        next.extend_from_slice(&route[b..c]);
        next.extend_from_slice(&route[a..b]);
        next.extend_from_slice(&route[d..]);
        *route = next;
    }

    fn adaptive_neighbor_prob(&self, temperature: f64, old_dist: f64, new_dist: f64) -> f64 {
        let mut last_improvement = Instant::now();
        if current_score < best_score {
            best_score = current_score;
            best.clone_from(&current);
            last_improvement = Instant::now();
        }
        if last_improvement.elapsed().as_millis() >= 50 {
            current.clone_from(&best);
            current_score = best_score;
            // Restart a short cooling cycle
            last_improvement = Instant::now();
        }
    }

    fn candidate_listing(
        &self,
        current: &mut [usize],
        current_score: &mut f64,
        rng: &mut XorShift64,
    ) {
        let mut candidates = vec![vec![]; n];
        for i in 0..n {
            let mut neighbors: Vec<usize> = (0..n).filter(|&j| i != j).collect();
            neighbors.sort_by(|&a, &b| dist[i][a].total_cmp(&dist[i][b]));
            neighbors.truncate();
            candidates[i] = neighbors;
        }
    }

    fn score(&self, vertices: &[usize]) -> f64 {
        vertices.windows(2).map(|w| self.dist(w[0], w[1])).sum()
    }

    fn adoption_rate(&self, temperature: f64, old_dist: f64, new_dist: f64) -> f64 {
        ((old_dist - new_dist).min(0.0) / temperature).exp()
    }

    fn local_search(
        &self,
        current: &mut [usize],
        current_score: &mut f64,
        rng: &mut XorShift64,
        temperature: f64,
    ) {
        let n: usize = current.len();
        let mut a: usize = rng.gen_range(n - 2) + 1;
        let mut b: usize = rng.gen_range(n - 2) + 1;
        while a == b {
            b = rng.gen_range(n - 2) + 1;
        }
        if a > b {
            std::mem::swap(&mut a, &mut b);
        }
        let old_dist =
            self.dist(current[a - 1], current[a]) + self.dist(current[b], current[b + 1]);
        let new_dist =
            self.dist(current[a - 1], current[b]) + self.dist(current[a], current[b + 1]);

        if rng.gen_range(1_000_000_usize)
            < (self.adoption_rate(temperature, old_dist, new_dist) * 1_000_000.0_f64) as usize
        {
            current[a..=b].reverse();
            *current_score += new_dist - old_dist;
        }
    }

    fn greedy(&self) -> Vec<usize> {
        // generate an initial seed of route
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
