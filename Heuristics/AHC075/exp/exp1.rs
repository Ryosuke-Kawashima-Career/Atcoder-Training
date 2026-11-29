use std::io::{self, Read, Write};
use std::time::Instant;

const N: usize = 60;

fn binom_table() -> Vec<Vec<u64>> {
    let mut c = vec![vec![0u64; N + 1]; N + 1];
    for i in 0..=N {
        c[i][0] = 1;
        for j in 1..=i {
            c[i][j] = c[i - 1][j - 1] + if j <= i - 1 { c[i - 1][j] } else { 0 };
        }
    }
    c
}

struct Solver {
    k: usize,
    target: u64,
    nodes: u64,
    limit: u64,
    chosen: Vec<usize>, // values chosen
    best: Option<Vec<usize>>,
}

impl Solver {
    // poly[0..=k]
    fn dfs(&mut self, v: usize, poly: &[u64], used: usize) -> bool {
        let cnt: u64 = poly.iter().sum();
        if cnt == self.target {
            self.best = Some(self.chosen.clone());
            return true;
        }
        if v > self.k || used == N {
            return false;
        }
        self.nodes += 1;
        if self.nodes > self.limit {
            return false;
        }
        let r = N - used;
        let k = self.k;
        // build successive polys for c = 1.. while count <= target
        let mut cur = poly.to_vec();
        let mut polys: Vec<Vec<u64>> = Vec::new();
        let mut cmax = 0usize;
        for _c in 1..=r {
            for s in (v..=k).rev() {
                cur[s] += cur[s - v];
            }
            let cc: u64 = cur.iter().sum();
            if cc > self.target {
                break;
            }
            polys.push(cur.clone());
            cmax = polys.len();
        }
        // try c from cmax down to 0
        for c in (0..=cmax).rev() {
            let p: &Vec<u64> = if c == 0 { &poly.to_vec().clone() } else { &polys[c - 1] };
            let pv = p.clone();
            let cnt2: u64 = pv.iter().sum();
            // upper bound: remaining r-c cards all at value v+1
            if v + 1 <= k {
                let mut ub = pv.clone();
                for _ in 0..(r - c) {
                    for s in ((v + 1)..=k).rev() {
                        ub[s] += ub[s - (v + 1)];
                    }
                }
                let ubc: u64 = ub.iter().sum();
                if ubc < self.target {
                    continue;
                }
            } else if cnt2 != self.target {
                continue;
            }
            for _ in 0..c {
                self.chosen.push(v);
            }
            if self.dfs(v + 1, &pv, used + c) {
                return true;
            }
            for _ in 0..c {
                self.chosen.pop();
            }
        }
        false
    }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let _n: usize = it.next().unwrap().parse().unwrap();
    let s: u64 = it.next().unwrap().parse().unwrap();
    let c = binom_table();
    // kmin: min k with sum_{j<=k} C(60,j) >= S
    let mut kmin = 0;
    let mut acc = 0u64;
    for j in 0..=N {
        acc += c[N][j];
        if acc >= s {
            kmin = j;
            break;
        }
    }
    let t0 = Instant::now();
    let mut found: Option<(usize, Vec<usize>)> = None;
    for k in kmin..=N {
        let mut sv = Solver { k, target: s, nodes: 0, limit: 3_000_000, chosen: vec![], best: None };
        let mut poly = vec![0u64; k + 1];
        poly[0] = 1;
        if sv.dfs(1, &poly, 0) {
            found = Some((k, sv.best.clone().unwrap()));
            break;
        }
        let _ = &mut poly;
        if t0.elapsed().as_secs_f64() > 20.0 { break; }
    }
    let out = io::stdout();
    let mut o = out.lock();
    match found {
        Some((k, vals)) => {
            writeln!(o, "S={} kmin={} kfound={} ncards={} elapsed={:.2}", s, kmin, k, vals.len(), t0.elapsed().as_secs_f64()).unwrap();
            writeln!(o, "vals={:?}", vals).unwrap();
        }
        None => {
            writeln!(o, "S={} kmin={} FAIL elapsed={:.2}", s, kmin, t0.elapsed().as_secs_f64()).unwrap();
        }
    }
}
