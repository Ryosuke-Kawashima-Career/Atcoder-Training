use proconio::input;
use std::collections::BTreeMap;
fn main() {
    input!{n: usize, lp: [(usize, usize); n]}
    // let mut curr_level: usize = 1;
    // dp[key=level] = minimum stamina
    let mut dp: BTreeMap<usize, usize> = BTreeMap::new();
    dp.insert(1, 0);
    for i in 0..n-1 {
        let mut next_dp = dp.clone();
        for (&level, &min_stamina) in dp.iter() {
            if level >= lp[i].0 {
                if next_dp.contains_key(&(level+1)) {
                    let curr_stamina = next_dp[&(level+1)];
                    next_dp.insert(level+1, curr_stamina.min(min_stamina+lp[i].1));
                } else {
                    next_dp.insert(level+1, min_stamina + lp[i].1);
                }
            }
        }
        dp = next_dp;
    }
    let mut min_stamina: usize = usize::MAX;
    for (&level, &stamina) in dp.range(lp[n-1].0..) {
        min_stamina = min_stamina.min(stamina + lp[n-1].1);
    }
    if min_stamina == usize::MAX {
        println!("-1");
    } else {
        println!("{}", min_stamina);
    }
}
