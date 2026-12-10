use proconio::input;
use proconio::marker::Usize1;
const N_COLORS: usize = 1_000_000_000;
fn main() {
    input! {n: usize, m: usize, ab: [(Usize1, Usize1); m], q: usize, xy: [(Usize1, usize); q]}
    let mut colors: Vec<usize> = vec![1; n];
    let mut graph: Vec<Vec<usize>> = vec![vec![]; n];
    for &(a, b) in ab.iter() {
        graph[a].push(b);
        graph[b].push(a);
    }
    for query in 0..q {
        let (x, y_color) = xy[query];
        let ans: usize = colors[x];
        println!("{}", ans);
        // the part of Getting and Updating the colors of neighbors is the bottleneck here
        for &neighbor in graph[x].iter() {
            colors[neighbor] = y_color;
        }
    }
}
