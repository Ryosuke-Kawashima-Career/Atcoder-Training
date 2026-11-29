use std::env;

fn rec(v: usize, k: usize, n: usize, used: usize, poly: &mut Vec<u64>, seen: &mut Vec<bool>, cnt_calls: &mut u64) {
    if v > k {
        let c: u64 = poly.iter().sum();
        if (c as usize) < seen.len() { seen[c as usize] = true; }
        *cnt_calls += 1;
        return;
    }
    // c_v from 0..=n-used
    let r = n - used;
    // c=0 case: just recurse
    rec(v + 1, k, n, used, poly, seen, cnt_calls);
    let mut c = 0;
    while c < r {
        for s in (v..=k).rev() { poly[s] += poly[s - v]; }
        c += 1;
        rec(v + 1, k, n, used + c, poly, seen, cnt_calls);
    }
    // undo
    for _ in 0..c { for s in v..=k { poly[s] -= poly[s - v]; } }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let n: usize = args[1].parse().unwrap();
    let k: usize = args[2].parse().unwrap();
    // max count = B_n(k)
    let mut b: u64 = 0;
    let mut c = vec![0u64; n + 1];
    c[0] = 1;
    for i in 1..=n { for j in (1..=i).rev() { c[j] += c[j-1]; } }
    for j in 0..=k.min(n) { b += c[j]; }
    let mut seen = vec![false; (b + 1) as usize];
    let mut poly = vec![0u64; k + 1];
    poly[0] = 1;
    let mut calls = 0u64;
    rec(1, k, n, 0, &mut poly, &mut seen, &mut calls);
    let hit = seen.iter().filter(|&&x| x).count();
    println!("n={} k={} maxcount={} configs={} distinct_counts={} coverage={:.4}", n, k, b, calls, hit, hit as f64 / b as f64);
    // also: longest gap
    let mut gap = 0; let mut cur = 0;
    for i in 1..=b as usize { if seen[i] { cur = 0; } else { cur += 1; if cur > gap { gap = cur; } } }
    println!("   longest_gap={}", gap);
}
