use proconio::input;
const INF: i64 = 1 << 60;
use std::collections::BinaryHeap;
struct Dijkstra {
    graph: Vec<Vec<(usize, i64)>>,
}
impl Dijkstra {
    fn new(graph: &Vec<Vec<(usize, i64)>>) -> Self {
        Dijkstra {
            graph: graph.clone(),
        }
    }
    fn distance(&self, graph: &Vec<Vec<(usize, i64)>>, n: usize) -> Vec<i64> {
        let mut min_dist: Vec<i64> = vec![INF; n + 1];
        min_dist[n] = 0;
        let mut pq = BinaryHeap::new();
        pq.push((0, n));
        while let Some((dist, u)) = pq.pop() {
            if dist > min_dist[u] {
                continue;
            }
            for (v, weight) in &self.graph[u] {
                if min_dist[*v] > min_dist[u] + weight {
                    min_dist[*v] = min_dist[u] + weight;
                    pq.push((min_dist[*v], *v));
                }
            }
        }
        min_dist
    }
}

fn main() {
    input! {n: usize, x: i64, a: [i64; n]}
    let mut graph: Vec<Vec<(usize, i64)>> = vec![vec![]; n + 1];
    for i in 0..n {
        graph[i].push(((i + 1) % n, x));
        graph[n].push((i, a[i]));
    }
    let mut dijkstra = Dijkstra::new(&graph);
    let min_dist: Vec<i64> = dijkstra.distance(&graph, n);
    let ans: i64 = min_dist.iter().sum();
    println!("{}", ans);
}
