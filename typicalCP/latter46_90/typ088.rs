use proconio::{input, marker::Usize1};

fn main() {
    input! {
        n: usize, q: usize, a: [usize; n], xy: [(Usize1, Usize1); q]
    }
    dfs(1, 0);
}

fn dfs(pos: usize, depth: usize) {}
