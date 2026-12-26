use proconio::{input, marker::Usize1};
use std::collections::VecDeque;

const INF: i64 = 1 << 60;

#[derive(Debug, Copy, Clone)]
struct Edge {
    to: usize,
    color: usize,
}

struct Graph {
    graph: Vec<Vec<Edge>>,
    prices: Vec<i64>,
    y_limit: i64,
}

impl Graph {
    fn new(n: usize, y: i64, p: &[i64], uvc: &[(usize, usize, usize)]) -> Self {
        let mut graph: Vec<Vec<Edge>> = vec![vec![]; n];
        for &(u, v, c) in uvc.iter() {
            graph[u].push(Edge { to: v, color: c });
            graph[v].push(Edge { to: u, color: c });
        }
        Self {
            graph,
            prices: p.to_vec(),
            y_limit: y,
        }
    }

    fn bfs_with_mask(&self, mask: usize) -> i64 {
        let n = self.graph.len();
        let mut dist = vec![INF; n];
        let mut que = VecDeque::new();

        dist[0] = 0;
        que.push_back(0);

        while let Some(curr) = que.pop_front() {
            if curr == n - 1 {
                return dist[n - 1];
            }
            for edge in &self.graph[curr] {
                // Traverse this passage only if we bought its color sticker
                if (mask >> edge.color) & 1 == 1 && dist[edge.to] == INF {
                    dist[edge.to] = dist[curr] + 1;
                    que.push_back(edge.to);
                }
            }
        }

        dist[n - 1]
    }

    fn solve(&self) -> Option<i64> {
        let mut min_time = INF;

        // Enumerate all 2^8 = 256 subsets of pass stickers bought at the entrance
        for mask in 0..(1usize << 8) {
            let mut cost = 0i64;
            for c in 0..8 {
                if (mask >> c) & 1 == 1 {
                    cost += self.prices[c];
                }
            }

            if cost <= self.y_limit {
                min_time = min_time.min(self.bfs_with_mask(mask));
            }
        }

        if min_time == INF {
            None
        } else {
            Some(min_time)
        }
    }
}

fn main() {
    input! {
        n: usize,
        m: usize,
        y: i64,
        p: [i64; 8],
        uvc: [(Usize1, Usize1, Usize1); m],
    }
    let graph = Graph::new(n, y, &p, &uvc);
    match graph.solve() {
        Some(min_time) => println!("{}", min_time),
        None => println!("-1"),
    }
}
