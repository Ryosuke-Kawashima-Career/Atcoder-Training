use std::env;

fn rec(v: usize, k: usize, n: usize, used: usize, poly: &mut Vec<u64>, seen: &mut Vec<u32>, kk: u32) {
    if v > k {
        let c: u64 = poly.iter().sum();
        if (c as usize) < seen.len() && seen[c as usize] == 0 { seen[c as usize] = kk; }
        return;
    }
    let r = n - used;
    rec(v + 1, k, n, used, poly, seen, kk);
    let mut c = 0;
    while c < r {
        for s in (v..=k).rev() { poly[s] += poly[s - v]; }
        c += 1;
        rec(v + 1, k, n, used + c, poly, seen, kk);
    }
    for _ in 0..c { for s in v..=k { poly[s] -= poly[s - v]; } }
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let n: usize = args[1].parse().unwrap();
    let kmaxx: usize = args[2].parse().unwrap();
    let total = 1usize << n;
    let mut seen = vec![0u32; total];
    for k in 1..=kmaxx {
        let mut poly = vec![0u64; k + 1];
        poly[0] = 1;
        rec(1, k, n, 0, &mut poly, &mut seen, k as u32);
        let cov = seen[1..total].iter().filter(|&&x| x != 0).count();
        // avg score analog over covered
        println!("k={} cumulative_cov={}/{} = {:.4}", k, cov, total - 1, cov as f64 / (total - 1) as f64);
    }
    // distribution of min-k
    let mut hist = std::collections::BTreeMap::new();
    for s in 1..total { *hist.entry(seen[s]).or_insert(0u64) += 1; }
    println!("minK histogram: {:?}", hist);
    let mut sum = 0.0; let mut cnt = 0u64;
    for s in 1..total { if seen[s] != 0 { sum += 260000.0 - 10000.0 * (seen[s] as f64).log2(); cnt += 1; } }
    println!("avg score over covered = {:.0} (covered {})", sum / cnt as f64, cnt);
}
