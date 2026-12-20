use proconio::input;
use std::collections::HashSet;
fn main() {
    input! {n: usize, m: usize, ab: [(usize, usize); m]}
    let mut set = HashSet::new();
    for &(a, b) in ab.iter() {
        set.insert((a.min(b), a.max(b)));
    }
    let ans: usize = set.len();
    println!("{}", ans);
}
