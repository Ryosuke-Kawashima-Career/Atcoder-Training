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
#[derive(Clone, Copy, Debug)]
struct Params {
    three_opt: bool,
    full_guidance: Option<[usize; 3]>,
    k: usize,
    guided: usize,
    target: f64,
    duration: f64,
    stall: f64,
}
impl Params {
    const fn new(k: usize, guided: usize, target: f64, duration: f64, stall: f64) -> Self {
        Self {
            three_opt: false,
            full_guidance: None,
            k,
            guided,
            target,
            duration,
            stall,
        }
    }
}
// Profile 3: candidate count, guided percentage, reheat target, duration and stall (ms).
const V6: Params = Params::new(5, 80, 5., 10., 25.);

const V7: Params = Params {
    three_opt: true,
    ..V6
};

const V8: Params = Params {
    full_guidance: Some([100; 3]),
    ..V7
};

// Percent of 3-opt proposals with both neighbors guided in each 300 ms phase.
const V9: Params = Params {
    full_guidance: Some([40, 70, 90]),
    ..V8
};

fn phase(ms: f64) -> usize {
    if ms < 300. {
        0
    } else if ms < 600. {
        1
    } else {
        2
    }
}

// The bonus is independent of record updates. It decays geometrically
// to 1 over the reheat window, returning exactly to the ongoing cooling schedule.
#[derive(Default)]
struct Reheat {
    until: f64,
    factor: f64,
    duration: f64,
}

impl Reheat {
    fn trigger(&mut self, ms: f64, baseline: f64, p: Params) {
        self.duration = p.duration;
        self.until = ms + self.duration;
        self.factor = (p.target / baseline).max(1.0);
    }

    fn temperature(&self, ms: f64, baseline: f64) -> f64 {
        if ms >= self.until || self.factor <= 1.0 {
            baseline
        } else {
            baseline * self.factor.powf((self.until - ms) / self.duration)
        }
    }
}

struct Solver<const MATRIX: bool> {
    distances: Vec<f64>,
    coord: Vec<(i64, i64)>,
}

struct Candidates {
    three_opt: bool,
    full_guidance: Option<[usize; 3]>,
    guided: usize,
    nearest: Vec<Vec<usize>>,
    position: Vec<usize>,
}

impl Candidates {
    // Choose two distinct neighbors of a random anchor. At most two of five
    // neighbors touch the anchor. Among the other three, some pair is nonadjacent.
    fn guided_triple(&self, route: &[usize], rng: &mut XorShift64) -> [usize; 3] {
        let n = self.position.len();
        let anchor = rng.gen_range(n);
        let list = &self.nearest[route[anchor]];
        debug_assert!(list.len() >= 5);
        loop {
            let i = rng.gen_range(list.len());
            let mut j = rng.gen_range(list.len() - 1);
            if j >= i {
                j += 1;
            }
            let mut cuts = [anchor, self.position[list[i]], self.position[list[j]]];
            cuts.sort_unstable();
            let [a, b, c] = cuts;
            if b - a >= 2 && c - b >= 2 && n - c + a >= 2 {
                return cuts;
            }
        }
    }

    fn refresh(&mut self, route: &[usize], first: usize, last: usize) {
        for i in first..=last {
            self.position[route[i]] = i;
        }
    }

    // Choose a nonadjacent pair. A46 has 150 cities and at most two adjacent cities.
    fn pair(&self, route: &[usize], rng: &mut XorShift64, relocate: bool) -> (usize, usize) {
        let n = self.position.len();
        let i = if relocate {
            1 + rng.gen_range(n - 1)
        } else {
            rng.gen_range(n)
        };
        let list = &self.nearest[route[i]];
        loop {
            let j = self.position[list[rng.gen_range(list.len())]];
            let gap = i.abs_diff(j);
            if gap <= 1 || gap == n - 1 {
                continue;
            }
            if relocate {
                // Moving to j puts the city next to its neighbor. City 1 stays fixed.
                return (i, j.max(1));
            }
            // Reverse between the two outgoing edges to connect route[i] and route[j].
            return (i.min(j) + 1, i.max(j));
        }
    }
}

impl<const MATRIX: bool> Solver<MATRIX> {
    fn new(coord: Vec<(i64, i64)>) -> Self {
        let n = coord.len();
        let mut s = Self {
            coord,
            distances: Vec::new(),
        };
        if MATRIX {
            // Symmetric row-major table. The diagonal stays zero.
            s.distances = vec![0.; n * n];
            for i in 0..n {
                for j in 0..i {
                    let d = s.euclidean(i, j);
                    s.distances[i * n + j] = d;
                    s.distances[j * n + i] = d;
                }
            }
        }
        s
    }

    #[inline]
    fn dist(&self, i: usize, j: usize) -> f64 {
        if MATRIX {
            self.distances[i * self.coord.len() + j]
        } else {
            self.euclidean(i, j)
        }
    }

    fn euclidean(&self, i: usize, j: usize) -> f64 {
        let dx = (self.coord[i].0 - self.coord[j].0) as f64;
        let dy = (self.coord[i].1 - self.coord[j].1) as f64;
        (dx * dx + dy * dy).sqrt()
    }

    fn solve_with(&self, p: Params, timer: Instant) -> Vec<usize> {
        let mut current: Vec<usize> = self.greedy();
        let mut current_score = self.score(&current);
        let mut candidates = self.candidate_listing(&current, p);
        let mut best = current.clone();
        let mut best_score: f64 = current_score;
        let mut rng: XorShift64 = XorShift64::new(2);
        let mut last_event_ms = 0.0;
        let mut heat = Reheat::default();
        const START_TEMP: f64 = 80.0;
        const END_TEMP: f64 = 0.2;
        loop {
            let ms = timer.elapsed().as_secs_f64() * 1000.0;
            let progress = ms / 900.0;
            if progress >= 1.0 {
                break;
            }
            let baseline = START_TEMP * (END_TEMP / START_TEMP).powf(progress);
            if Self::kick_due(ms, last_event_ms, p) {
                heat.trigger(ms, baseline, p);
                current_score = self.double_bridge_kick(&best, &mut current, &mut rng);
                candidates.refresh(&current, 0, current.len() - 2);
                last_event_ms = ms;
            } else {
                let temperature = heat.temperature(ms, baseline);
                self.propose(
                    &mut current,
                    &mut current_score,
                    &mut rng,
                    temperature,
                    ms,
                    &mut candidates,
                );
            }
            if current_score < best_score {
                last_event_ms = ms;
                best_score = current_score;
                best.clone_from(&current);
            }
        }
        best
    }

    // Cuts after a, b and c leave two internal blocks X and Y. These are
    // the four reconnections that replace all three undirected edges.
    fn three_deltas(&self, r: &[usize], [a, b, c]: [usize; 3]) -> [f64; 4] {
        let (u, x, z, y, w, v) = (r[a], r[a + 1], r[b], r[b + 1], r[c], r[c + 1]);
        let old = self.dist(u, x) + self.dist(z, y) + self.dist(w, v);
        [
            self.dist(u, z) + self.dist(x, w) + self.dist(y, v) - old, // rev X, rev Y
            self.dist(u, y) + self.dist(w, x) + self.dist(z, v) - old, // Y, X
            self.dist(u, w) + self.dist(y, x) + self.dist(z, v) - old, // rev Y, X
            self.dist(u, y) + self.dist(w, z) + self.dist(x, v) - old, // Y, rev X
        ]
    }

    fn reconnect(r: &mut [usize], [a, b, c]: [usize; 3], kind: usize) {
        if kind == 0 || kind == 3 {
            r[a + 1..=b].reverse();
        }
        if kind == 0 || kind == 2 {
            r[b + 1..=c].reverse();
        }
        if kind != 0 {
            r[a + 1..=c].rotate_left(b - a);
        }
    }

    fn three_opt(
        &self,
        r: &mut [usize],
        score: &mut f64,
        rng: &mut XorShift64,
        temperature: f64,
        ms: f64,
        index: &mut Candidates,
    ) -> (bool, bool, bool) {
        let n = r.len() - 1;
        // Draw the mode once per proposal. Retrying invalid cuts must not bias the mix.
        let full = index.full_guidance.is_some_and(|rates| {
            let pct = rates[phase(ms)];
            pct == 100 || rng.gen_range(100) < pct
        });
        // V8/V9 always guide at least the first pair. Preserve V7's uniform branch.
        let guided = index.full_guidance.is_some() || rng.gen_range(100) < index.guided;
        let [a, b, c] = if full {
            index.guided_triple(r, rng)
        } else {
            loop {
                let mut cuts = if guided {
                    let (left, right) = index.pair(r, rng, false);
                    [left - 1, right, rng.gen_range(n)]
                } else {
                    [rng.gen_range(n), rng.gen_range(n), rng.gen_range(n)]
                };
                cuts.sort_unstable();
                let [a, b, c] = cuts;
                if b - a >= 2 && c - b >= 2 && n - c + a >= 2 {
                    break cuts;
                }
            }
        };
        let deltas = self.three_deltas(r, [a, b, c]);
        let kind = (0..4)
            .min_by(|&i, &j| deltas[i].total_cmp(&deltas[j]))
            .unwrap();
        let delta = deltas[kind];
        let accepted = rng.gen_range(1_000_000)
            < (self.adoption_rate(temperature, 0., delta) * 1_000_000.) as usize;
        if accepted {
            Self::reconnect(r, [a, b, c], kind);
            index.refresh(r, a + 1, c);
            *score += delta;
        }
        (guided, accepted, full)
    }

    // V6 consumes no extra random draws. V7 keeps the 70/30 mix on the other 90%.
    fn propose(
        &self,
        route: &mut [usize],
        score: &mut f64,
        rng: &mut XorShift64,
        temperature: f64,
        ms: f64,
        index: &mut Candidates,
    ) -> (bool, bool, Option<(bool, bool)>) {
        if index.three_opt && rng.gen_range(100) < 10 {
            let (guided, accepted, full) =
                self.three_opt(route, score, rng, temperature, ms, index);
            (false, guided, Some((accepted, full)))
        } else {
            let (or, guided) = self.mixed_search(route, score, rng, temperature, Some(index));
            (or, guided, None)
        }
    }

    // Return the move type and whether it used a candidate list for the visualizer.
    fn mixed_search(
        &self,
        route: &mut [usize],
        score: &mut f64,
        rng: &mut XorShift64,
        temperature: f64,
        candidates: Option<&mut Candidates>,
    ) -> (bool, bool) {
        let relocate = rng.gen_range(100) < 30;
        let guided = candidates
            .as_ref()
            .is_some_and(|c| rng.gen_range(100) < c.guided);
        let count = route.len() - 2;
        let (a, b) = if guided {
            candidates.as_ref().unwrap().pair(route, rng, relocate)
        } else if relocate {
            let from = rng.gen_range(count) + 1;
            let mut to = rng.gen_range(count - 1) + 1;
            if to >= from {
                to += 1;
            }
            (from, to)
        } else {
            let a = rng.gen_range(count) + 1;
            let mut b = rng.gen_range(count) + 1;
            while a == b {
                b = rng.gen_range(count) + 1;
            }
            (a.min(b), a.max(b))
        };
        let delta = if relocate {
            self.relocation_delta(route, a, b)
        } else {
            let old = self.dist(route[a - 1], route[a]) + self.dist(route[b], route[b + 1]);
            let new = self.dist(route[a - 1], route[b]) + self.dist(route[a], route[b + 1]);
            new - old
        };
        if rng.gen_range(1_000_000)
            < (self.adoption_rate(temperature, 0., delta) * 1_000_000.) as usize
        {
            if relocate {
                Self::relocate(route, a, b);
            } else {
                route[a..=b].reverse();
            }
            *score += delta;
            if let Some(index) = candidates {
                index.refresh(route, a.min(b), a.max(b));
            }
        }
        (relocate, guided)
    }

    // 'to' is the final index of the relocated city. The insertion edge
    // lies just before that index for left moves and just after it for right moves.
    fn relocation_delta(&self, route: &[usize], from: usize, to: usize) -> f64 {
        let edge = if to < from { to - 1 } else { to };
        let (a, b, c) = (route[from - 1], route[from], route[from + 1]);
        let (d, e) = (route[edge], route[edge + 1]);
        let old = self.dist(a, b) + self.dist(b, c) + self.dist(d, e);
        let new = self.dist(a, c) + self.dist(d, b) + self.dist(b, e);
        new - old
    }

    fn relocate(route: &mut [usize], from: usize, to: usize) {
        if from < to {
            route[from..=to].rotate_left(1);
        } else {
            route[to..=from].rotate_right(1);
        }
    }

    fn kick_due(ms: f64, last_event_ms: f64, p: Params) -> bool {
        ms < 850.0 && ms - last_event_ms >= p.stall
    }

    // Reconnect A B C D E as A D C B E, keeping both copies of city 1 fixed.
    fn double_bridge_kick(
        &self,
        best: &[usize],
        current: &mut [usize],
        rng: &mut XorShift64,
    ) -> f64 {
        let n = best.len() - 1;
        assert!(n >= 8);
        let [a, b, c, d] = loop {
            let mut cuts = [0; 4];
            for cut in &mut cuts {
                *cut = 1 + rng.gen_range(n - 1);
            }
            cuts.sort_unstable();
            if cuts.windows(2).all(|w| w[1] - w[0] >= 2) {
                break cuts;
            }
        };
        let mut offset = 0;
        for part in [
            &best[..a],
            &best[c..d],
            &best[b..c],
            &best[a..b],
            &best[d..],
        ] {
            current[offset..offset + part.len()].copy_from_slice(part);
            offset += part.len();
        }
        self.score(current)
    }

    // TODO: V3+ adaptive probabilities
    // fn adaptive_neighbor_prob(&self, temperature: f64, old_dist: f64, new_dist: f64) -> f64 {}

    fn candidate_listing(&self, route: &[usize], p: Params) -> Candidates {
        let n = self.coord.len();
        let nearest = (0..n)
            .map(|i| {
                let mut ids: Vec<_> = (0..n).filter(|&j| j != i).collect();
                ids.sort_unstable_by_key(|&j| {
                    let dx = self.coord[i].0 - self.coord[j].0;
                    let dy = self.coord[i].1 - self.coord[j].1;
                    (dx * dx + dy * dy, j)
                });
                ids.truncate(p.k);
                ids
            })
            .collect();
        let mut index = Candidates {
            three_opt: p.three_opt,
            full_guidance: p.full_guidance,
            guided: p.guided,
            nearest,
            position: vec![0; n],
        };
        index.refresh(route, 0, n - 1);
        index
    }

    fn score(&self, vertices: &[usize]) -> f64 {
        vertices.windows(2).map(|w| self.dist(w[0], w[1])).sum()
    }

    fn adoption_rate(&self, temperature: f64, old_dist: f64, new_dist: f64) -> f64 {
        ((old_dist - new_dist).min(0.0) / temperature).exp()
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
    let timer = Instant::now();
    let solver = Solver::<true>::new(xy);
    let cities: Vec<usize> = solver.solve_with(V9, timer);
    for &city in cities.iter() {
        println!("{}", city + 1);
    }
}
