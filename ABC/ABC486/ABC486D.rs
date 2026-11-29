use proconio::input;
use std::collections::BTreeMap;
// ABC486D
// Q. monsters = (level, stamina consumption). The player's initial level is 1. Find out the minimum stamina consumption.
// A. DP implemented by Binary map
fn main() {
    input!{n: usize, lp: [(usize, usize); n]}
    // dp[key=level] = minimum stamina
    let mut dp: BTreeMap<usize, usize> = BTreeMap::new();
    dp.insert(1, 0);
    for &(required_level, cost) in &lp[..n - 1] {
        let eligible_states: Vec<_> = dp
            .range(required_level..)
            .map(|(&level, &stamina)| (level, stamina))
            .collect();
        for (level, stamina) in eligible_states {
            let next_stamina = stamina + cost;
            dp.entry(level + 1)
                .and_modify(|best| *best = (*best).min(next_stamina))
                .or_insert(next_stamina);
        }
    }
    let mut min_stamina: usize = usize::MAX;
    for (_, &stamina) in dp.range(lp[n-1].0..) {
        min_stamina = min_stamina.min(stamina + lp[n-1].1);
    }
    if min_stamina == usize::MAX {
        println!("-1");
    } else {
        println!("{}", min_stamina);
    }
}
