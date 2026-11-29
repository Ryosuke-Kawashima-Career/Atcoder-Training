use std::env;
use std::time::Instant;

struct Dfs {
    n: usize,
    k: usize,
    target: u64,
    binom: Vec<Vec<u64>>,
    nodes: u64,
    limit: u64,
    cur: Vec<usize>,
    sol: Option<Vec<usize>>,
}
#[inline]
fn get(v: &[u64], x: usize) -> u64 { if x < v.len() { v[x] } else { 0 } }
impl Dfs {
    fn ub(&self, vv: &[u64], v: usize, rem: usize) -> u64 {
        let mut s: u64 = 0;
        for j in 0..=rem {
            let y = j * v;
            if y >= vv.len() { break; }
            let a = vv[y].saturating_add(get(vv, y + v));
            if a == 0 { break; }
            s = s.saturating_add(self.binom[rem][j].saturating_mul(a));
            if s >= self.target { return s; }
        }
        s
    }
    fn dfs(&mut self, i: usize, lo: usize, vv: &Vec<u64>) -> bool {
        if i == self.n { if vv[0] == self.target { self.sol = Some(self.cur.clone()); return true; } return false; }
        self.nodes += 1;
        if self.nodes > self.limit { return false; }
        let kp1 = self.k + 1;
        if vv[0] > self.target { return false; }
        let need = self.target - vv[0];
        let mut a = lo; let mut b = kp1;
        while a < b { let mid = (a + b) / 2; if get(vv, mid) <= need { b = mid } else { a = mid + 1 } }
        let vmin = a;
        if vmin >= kp1 {
            if vv[0] == self.target { for j in i..self.n { self.cur[j] = kp1; } self.sol = Some(self.cur.clone()); return true; }
            return false;
        }
        let rem = self.n - i - 1;
        let mut a2 = vmin; let mut b2 = kp1;
        while a2 < b2 { let mid = (a2 + b2 + 1) / 2; if self.ub(vv, mid, rem) >= self.target { a2 = mid } else { b2 = mid - 1 } }
        if self.ub(vv, a2, rem) < self.target { return false; }
        let vmax = a2;
        let mut nv = vec![0u64; vv.len()];
        for v in vmin..=vmax {
            for x in 0..vv.len() { nv[x] = vv[x] + get(vv, x + v); }
            self.cur[i] = v;
            if self.dfs(i + 1, v, &nv) { return true; }
            if self.nodes > self.limit { return false; }
        }
        false
    }
}
fn try_k(n: usize, k: usize, target: u64, limit: u64, binom: &Vec<Vec<u64>>) -> (Option<Vec<usize>>, u64) {
    let mut d = Dfs { n, k, target, binom: binom.clone(), nodes: 0, limit, cur: vec![k+1; n], sol: None };
    let mut vv = vec![0u64; k + 2];
    for x in 0..=k { vv[x] = 1; }
    d.dfs(0, 1, &vv);
    (d.sol, d.nodes)
}
fn main() {
    // args: n target kmax limit
    let args: Vec<String> = env::args().collect();
    let n: usize = args[1].parse().unwrap();
    let target: u64 = args[2].parse().unwrap();
    let kmax: usize = args[3].parse().unwrap();
    let limit: u64 = args[4].parse().unwrap();
    let mut binom = vec![vec![0u64; n + 1]; n + 1];
    for i in 0..=n { binom[i][0] = 1; for j in 1..=i { binom[i][j] = binom[i-1][j-1] + binom[i-1][j]; } }
    let t0 = Instant::now();
    // kmin from max-count bound
    let mut kmin = n; let mut acc=0u64;
    for j in 0..=n { acc += binom[n][j]; if acc >= target { kmin = j; break; } }
    let mut tot = 0u64;
    for k in kmin..=kmax {
        let (sol, nodes) = try_k(n, k, target, limit, &binom);
        tot += nodes;
        if let Some(a) = sol {
            println!("n={} S={} FOUND k={} kmin={} ratio={:.2} nodes_k={} nodes_tot={} t={:.3}", n, target, k, kmin, k as f64/kmin as f64, nodes, tot, t0.elapsed().as_secs_f64());
            let _ = a; return;
        }
        if t0.elapsed().as_secs_f64() > 60.0 { println!("n={} S={} TIMEOUT at k={} kmin={} nodes_tot={}", n, target, k, kmin, tot); return; }
    }
    println!("n={} S={} NOTFOUND up to k={} kmin={} t={:.3}", n, target, kmax, kmin, t0.elapsed().as_secs_f64());
}
