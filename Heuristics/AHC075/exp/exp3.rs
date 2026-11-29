use std::io::{self, Read};
use std::time::Instant;
use std::env;

const N: usize = 60;

struct Dfs {
    k: usize,
    target: u64,
    binom: Vec<Vec<u64>>,
    nodes: u64,
    limit: u64,
    cur: [usize; N],
    sol: Option<[usize; N]>,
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
        if i == N { if vv[0] == self.target { self.sol = Some(self.cur); return true; } return false; }
        self.nodes += 1;
        if self.nodes > self.limit { return false; }
        let kp1 = self.k + 1;
        if vv[0] > self.target { return false; }
        let need = self.target - vv[0];
        let mut a = lo; let mut b = kp1;
        while a < b { let mid = (a + b) / 2; if get(vv, mid) <= need { b = mid } else { a = mid + 1 } }
        let vmin = a;
        if vmin >= kp1 {
            if vv[0] == self.target {
                for j in i..N { self.cur[j] = kp1; }
                self.sol = Some(self.cur);
                return true;
            }
            return false;
        }
        let rem = N - i - 1;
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

fn try_k(k: usize, target: u64, limit: u64, binom: &Vec<Vec<u64>>) -> (Option<[usize; N]>, u64) {
    let mut d = Dfs { k, target, binom: binom.clone(), nodes: 0, limit, cur: [k + 1; N], sol: None };
    let mut vv = vec![0u64; k + 2];
    for x in 0..=k { vv[x] = 1; }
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
    let klist: Vec<usize> = if args.len() > 1 {
        args[1..].iter().map(|x| x.parse().unwrap()).collect()
    } else { vec![60, 80, 100, 128, 160, 200, 256, 320, 400, 512] };
    let mut binom = vec![vec![0u64; N + 1]; N + 1];
    for i in 0..=N { binom[i][0] = 1; for j in 1..=i { binom[i][j] = binom[i-1][j-1] + binom[i-1][j]; } }
    let t0 = Instant::now();
    for k in klist {
        let (sol, nodes) = try_k(k, s, 2_000_000, &binom);
        match sol {
            Some(a) => {
                let w: u64 = a.iter().map(|&x| x as u64).sum();
                println!("k={} OK nodes={} t={:.3} W={} vals={:?}", k, nodes, t0.elapsed().as_secs_f64(), w, &a[..]);
                return;
            }
            None => println!("k={} fail nodes={} t={:.3}", k, nodes, t0.elapsed().as_secs_f64()),
        }
    }
}
