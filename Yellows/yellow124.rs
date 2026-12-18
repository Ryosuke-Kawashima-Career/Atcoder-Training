use proconio::input;
use std::collections::VecDeque;

// ABC010 D: Infidelity Prevention (Min-Cut = Max-Flow via Dinic's Algorithm)
// Graph vertices:
//   0    : Source (Takahashi)
//   1..n : Other SNS users
//   n    : Virtual Sink ("a marked girl reads the message")

#[derive(Clone, Copy)]
struct Edge {
    to: usize,
    cap: usize,
    rev: usize,
}

struct Solver {
    graph: Vec<Vec<Edge>>,
    level: Vec<usize>,
    iter: Vec<usize>,
}

impl Solver {
    fn new(n: usize, marked_girls: &[usize], edges: &[(usize, usize)]) -> Self {
        let mut solver = Self {
            graph: vec![vec![]; n + 1],
            level: vec![usize::MAX; n + 1],
            iter: vec![0; n + 1],
        };

        for &(a, b) in edges {
            solver.add_edge(a, b, 1);
            solver.add_edge(b, a, 1);
        }

        for &p in marked_girls {
            solver.add_edge(p, n, 1);
        }

        solver
    }

    fn add_edge(&mut self, from: usize, to: usize, cap: usize) {
        let fwd_idx = self.graph[from].len();
        let rev_idx = self.graph[to].len();
        self.graph[from].push(Edge {
            to,
            cap,
            rev: rev_idx,
        });
        self.graph[to].push(Edge {
            to: from,
            cap: 0,
            rev: fwd_idx,
        });
    }

    /// Builds the level graph from `source` via BFS.
    fn bfs_get_level(&mut self, source: usize) {
        self.level.fill(usize::MAX);
        self.level[source] = 0;
        let mut queue = VecDeque::new();
        queue.push_back(source);

        while let Some(curr) = queue.pop_front() {
            for edge in &self.graph[curr] {
                if edge.cap > 0 && self.level[edge.to] == usize::MAX {
                    self.level[edge.to] = self.level[curr] + 1;
                    queue.push_back(edge.to);
                }
            }
        }
    }

    /// Pushes augmenting flow along the level graph using current-arc optimization.
    fn dfs_send_flow(&mut self, pos: usize, sink: usize, flow: usize) -> usize {
        if pos == sink {
            return flow;
        }

        while self.iter[pos] < self.graph[pos].len() {
            let idx = self.iter[pos];
            let edge = self.graph[pos][idx];
            if edge.cap > 0 && self.level[pos] + 1 == self.level[edge.to] {
                let pushed = self.dfs_send_flow(edge.to, sink, flow.min(edge.cap));
                if pushed > 0 {
                    self.graph[pos][idx].cap -= pushed;
                    self.graph[edge.to][edge.rev].cap += pushed;
                    return pushed;
                }
            }
            self.iter[pos] += 1;
        }
        0
    }

    /// Computes maximum flow from `source` to `sink` using Dinic's algorithm.
    fn max_flow(&mut self, source: usize, sink: usize) -> usize {
        let mut total_flow = 0;

        loop {
            self.bfs_get_level(source);
            if self.level[sink] == usize::MAX {
                break;
            }
            self.iter.fill(0);
            loop {
                let pushed = self.dfs_send_flow(source, sink, usize::MAX);
                if pushed == 0 {
                    break;
                }
                total_flow += pushed;
            }
        }
        total_flow
    }
}

fn main() {
    input! {
        n: usize,
        g: usize,
        e: usize,
        p: [usize; g],
        ab: [(usize, usize); e],
    }

    let mut solver = Solver::new(n, &p, &ab);
    let ans = solver.max_flow(0, n);
    println!("{}", ans);
}
