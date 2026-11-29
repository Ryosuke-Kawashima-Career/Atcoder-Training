use std::env;
fn rec(v: usize, k: usize, n: usize, used: usize, poly: &mut Vec<u64>, seen: &mut Vec<u32>, cfg: &mut Vec<Vec<usize>>, cur: &mut Vec<usize>, kk: u32) {
    if v > k {
        let c: u64 = poly.iter().sum();
        if (c as usize) < seen.len() && seen[c as usize] == 0 { seen[c as usize] = kk; cfg[c as usize] = cur.clone(); }
        return;
    }
    let r = n - used;
    rec(v + 1, k, n, used, poly, seen, cfg, cur, kk);
    let mut c = 0;
    while c < r {
        for s in (v..=k).rev() { poly[s] += poly[s - v]; }
        c += 1; cur.push(v);
        rec(v + 1, k, n, used + c, poly, seen, cfg, cur, kk);
    }
    for _ in 0..c { for s in v..=k { poly[s] -= poly[s - v]; } cur.pop(); }
}
fn main() {
    let args: Vec<String> = env::args().collect();
    let n: usize = args[1].parse().unwrap();
    let kmaxx: usize = args[2].parse().unwrap();
    let total = 1usize << n;
    let mut seen = vec![0u32; total];
    let mut cfg = vec![Vec::new(); total];
    for k in 1..=kmaxx {
        let mut poly = vec![0u64; k + 1]; poly[0] = 1;
        let mut cur = Vec::new();
        rec(1, k, n, 0, &mut poly, &mut seen, &mut cfg, &mut cur, k as u32);
    }
    for s in [100usize, 300, 500, 512, 700, 777, 900, 1000, 1023, 511, 341] {
        if s < total { println!("S={:4} mink={:2} cfg={:?}", s, seen[s], cfg[s]); }
    }
    // print configs for a spread of S
    for s in (1..total).step_by(total/24) { println!("S={:4} mink={:2} cfg={:?}", s, seen[s], cfg[s]); }
}
