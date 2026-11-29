use std::io::{self, Read};
use std::time::Instant;
use std::env;

const N: usize = 60;

struct Dfs {
    r: usize,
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
        if i == self.r {
            if vv[0] == self.target { self.sol = Some(self.cur.clone()); return true; }
            return false;
        }
        self.nodes += 1;
        if self.nodes > self.limit { return false; }
        let kp1 = self.k + 1;
        if vv[0] > self.target { return false; }
        let need = self.target - vv[0];
        let mut a = lo; let mut b = kp1;
        while a < b { let mid = (a + b) / 2; if get(vv, mid) <= need { b = mid } else { a = mid + 1 } }
        let vmin = a;
        if vmin >= kp1 {
            if vv[0] == self.target { for j in i..self.r { self.cur[j] = kp1; } self.sol = Some(self.cur.clone()); return true; }
            return false;
        }
        let rem = self.r - i - 1;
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

fn try_mk(m: usize, k: usize, target: u64, limit: u64, binom: &Vec<Vec<u64>>) -> (Option<Vec<usize>>, u64) {
    let r = N - m;
    let a = k - m;
    // g(s) = Tail_m(s-a) for s in 0..=k+1
    let mut tail = vec![0u64; m + 2];
    for y in (0..=m).rev() { tail[y] = tail[y + 1] + binom[m][y]; }
    let mut vv = vec![0u64; k + 2];
    for s in 0..=k + 1 {
        let y = s as i64 - a as i64;
        vv[s] = if y <= 0 { tail[0] } else if (y as usize) > m { 0 } else { tail[y as usize] };
    }
    let mut d = Dfs { r, k, target, binom: binom.clone(), nodes: 0, limit, cur: vec![k + 1; r], sol: None };
    d.dfs(0, 1, &vv);
    (d.sol, d.nodes)
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let _n: usize = it.next().unwrap().parse().unwrap();
    let s: u64 = it.next().unwrap().parse().unwrap();
    let args: Vec<String> = env::args().collect();
    let limit: u64 = if args.len() > 1 { args[1].parse().unwrap() } else { 1_000_000 };
    let rmaxx: usize = if args.len() > 2 { args[2].parse().unwrap() } else { 26 };
    let mut binom = vec![vec![0u64; N + 2]; N + 2];
    for i in 0..=N + 1 { binom[i][0] = 1; for j in 1..=i { binom[i][j] = binom[i-1][j-1] + binom[i-1][j]; } }
    let mut kmin = N; let mut acc = 0u64;
    for j in 0..=N { acc += binom[N][j]; if acc >= s { kmin = j; break; } }
    let t0 = Instant::now();
    for k in kmin..=200 {
        for r in 1..=rmaxx {
            let m = N - r;
            if m > k { continue; }
            if (m as u32) < 63 && (1u64 << m) > s { continue; }
            let (sol, nodes) = try_mk(m, k, s, limit, &binom);
            if let Some(w) = sol {
                let mut all: Vec<usize> = vec![1; m];
                all.extend(w.iter().cloned());
                all.sort();
                println!("S={} kmin={} FOUND k={} r={} m={} nodes={} t={:.3}", s, kmin, k, r, m, nodes, t0.elapsed().as_secs_f64());
                println!("  vals={:?}", all);
                return;
            }
        }
        if t0.elapsed().as_secs_f64() > 60.0 { println!("S={} TIMEOUT at k={} kmin={}", s, k, kmin); return; }
    }
    println!("S={} NOTFOUND kmin={} t={:.3}", s, kmin, t0.elapsed().as_secs_f64());
}
