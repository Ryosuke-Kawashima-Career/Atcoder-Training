use proconio::{input, marker::Usize1};
const MOD: usize = 1_000_000_007;

fn main() {
    input! {n: usize, c: [char; n], ab: [(Usize1, Usize1); n-1]}
    let mut tree: Vec<Vec<usize>> = vec![vec![]; n];
    for &(a, b) in ab.iter() {
        tree[a].push(b);
        tree[b].push(a);
    }
    let mut count_a: Vec<usize> = vec![0; n];
    let mut count_b: Vec<usize> = vec![0; n];
}
