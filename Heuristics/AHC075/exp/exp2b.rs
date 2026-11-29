use std::io::{self, Read};
use std::time::Instant;

const N: usize = 60;

struct Rng(u64);
impl Rng {
    fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x << 13; x ^= x >> 7; x ^= x << 17;
        self.0 = x; x
    }
    fn below(&mut self, n: u64) -> u64 { self.next() % n }
}

// poly truncated at degree k
#[derive(Clone)]
struct St {
    k: usize,
    p: Vec<u64>,   // 0..=k
    a: [usize; N], // values in 1..=k+1 (k+1 = unused)
    cnt: u64,
}

impl St {
    fn new(k: usize) -> Self {
        let mut p = vec![0u64; k + 1];
        p[0] = 1;
        St { k, p, a: [k + 1; N], cnt: 1 }
    }
    fn add(&mut self, v: usize) {
        if v <= self.k {
            for s in (v..=self.k).rev() { self.p[s] += self.p[s - v]; }
        }
    }
    fn rem(&mut self, v: usize) {
        if v <= self.k {
            for s in v..=self.k { self.p[s] -= self.p[s - v]; }
        }
    }
    fn total(&self) -> u64 { self.p.iter().sum() }
    fn set(&mut self, i: usize, v: usize) {
        self.rem(self.a[i]);
        self.a[i] = v;
        self.add(v);
        self.cnt = self.total();
    }
}

fn solve_k(k: usize, target: u64, rng: &mut Rng, iters: u64) -> Option<[usize; N]> {
    let mut st = St::new(k);
    for i in 0..N { st.set(i, 1); }
    if st.cnt < target { return None; }
    let mut best_err = st.cnt.abs_diff(target);
    let mut pre = vec![0u64; k + 2];
    for _it in 0..iters {
        if best_err == 0 { break; }
        // evaluate all single-card moves, take best
        let mut bi = usize::MAX; let mut bv = 0usize; let mut be = best_err;
        for i in 0..N {
            let old = st.a[i];
            st.rem(old);
            // prefix sums
            pre[0] = 0;
            for t in 0..=k { pre[t + 1] = pre[t] + st.p[t]; }
            let base = pre[k + 1];
            // new value v: cnt = base + pre[k-v+1]  (v<=k), or base (v>k)
            // want pre[k-v+1] closest to target-base (if target>=base)
            // candidates: v in 1..=k+1 -> idx = k-v+1 in 0..=k
            let want = target as i128 - base as i128;
            // binary search over pre (nondecreasing)
            let mut lo = 0usize; let mut hi = k + 1;
            while lo < hi {
                let mid = (lo + hi) / 2;
                if (pre[mid] as i128) < want { lo = mid + 1; } else { hi = mid; }
            }
            for &idx in &[lo.saturating_sub(1), lo, (lo + 1).min(k + 1)] {
                let c = base + pre[idx];
                let e = c.abs_diff(target);
                let v = k + 1 - idx;
                if e < be { be = e; bi = i; bv = v; }
            }
            st.add(old);
        }
        if bi == usize::MAX { break; }
        st.set(bi, bv);
        best_err = be;
    }
    let _ = rng;
    if best_err == 0 { Some(st.a) } else { eprintln!("  k={} err={} cnt={} iters_used", k, best_err, st.cnt); None }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut it = input.split_whitespace();
    let _n: usize = it.next().unwrap().parse().unwrap();
    let s: u64 = it.next().unwrap().parse().unwrap();
    // kmin
    let mut c = vec![vec![0u64; N + 1]; N + 1];
    for i in 0..=N { c[i][0] = 1; for j in 1..=i { c[i][j] = c[i-1][j-1] + c[i-1][j]; } }
    let mut kmin = N; let mut acc = 0u64;
    for j in 0..=N { acc += c[N][j]; if acc >= s { kmin = j; break; } }
    let t0 = Instant::now();
    let mut rng = Rng(12345);
    let mut res = None;
    for k in kmin..=N {
        if let Some(a) = solve_k(k, s, &mut rng, 5000) {
            res = Some((k, a));
            break;
        }
    }
    match res {
        Some((k, a)) => {
            let mut v: Vec<usize> = a.to_vec(); v.sort();
            println!("S={} kmin={} kfound={} t={:.3}", s, kmin, k, t0.elapsed().as_secs_f64());
            println!("  vals={:?}", v);
        }
        None => println!("S={} kmin={} FAIL t={:.3}", s, kmin, t0.elapsed().as_secs_f64()),
    }
}
