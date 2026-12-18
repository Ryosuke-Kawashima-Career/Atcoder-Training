use proconio::input;
use std::collections::VecDeque;

// ABC010 D: Infidelity Prevention (Min-Cut = Max-Flow via Dinic's Algorithm)
// Graph vertices:
//   0      : Source (Takahashi)
//   1..n   : Other SNS users
//   n      : Virtual Sink ("a marked girl reads the message")

#[derive(Clone, Copy)]
struct Edge {
    to: usize,
    cap: usize,
    rev: usize, // index of the reverse edge inside `graph[to]`
}

struct Solver {
    graph: Vec<Vec<Edge>>,
    level: Vec<usize>, // shortest hop distance from source in residual graph
    iter: Vec<usize>,  // current-arc pointer to skip dead edges in DFS
}

impl Solver {
    fn new(n: usize, marked_girls: &[usize], edges: &[(usize, usize)]) -> Self {
        let mut solver = Self {
            graph: vec![vec![]; n + 1],
            level: vec![usize::MAX; n + 1],
            iter: vec![0; n + 1],
        };

        // TODO 2a: Add each friendship `(a, b)` as an undirected capacity-1 edge.
        //          Why? Cutting it (cost 1) = unfriending `a` and `b`.
        //          Hint: Call `solver.add_edge(a, b, 1)` and `solver.add_edge(b, a, 1)`.
        for &(a, b) in edges {
            solver.add_edge(a, b, 1);
            solver.add_edge(b, a, 1);
        }

        // TODO 2b: For each marked girl `p`, add a DIRECTED capacity-1 edge `p -> n` (sink).
        //          Why directed? Changing `p`'s password (cost 1) stops `p` from reading
        //          the message, without stopping Takahashi from traversing through `p`.
        for &p in marked_girls {
            solver.add_edge(p, n, 1);
        }

        solver
    }

    fn add_edge(&mut self, from: usize, to: usize, cap: usize) {
        // TODO 1: Push a forward edge `(to, cap, rev_idx)` to `self.graph[from]`
        //         and its paired reverse edge `(from, 0, fwd_idx)` to `self.graph[to]`.
        //         Hint:
        //           let fwd_idx = self.graph[from].len();
        //           let rev_idx = self.graph[to].len();
        //           (careful: push forward first, then reverse with `rev: fwd_idx`)
        let fwd_idx: usize = self.graph[from].len();
        let rev_idx: usize = self.graph[to].len();
        let fwd_edge: (usize, usize, usize) = (to, cap, rev_idx);
        let rev_edge: (usize, usize, usize) = (from, 0, fwd_idx);
        self.graph[from].push(fwd_edge);
        self.graph[to].push(rev_edge);
    }

    /// Step A of each Dinic phase: build the Level Graph via BFS.
    fn bfs_get_level(&mut self, source: usize) {
        // TODO 3:
        //   1. Reset `self.level.fill(usize::MAX)`.
        //   2. Set `self.level[source] = 0` and push `source` to a `VecDeque`.
        //   3. While popping `u`:
        //        For each `edge` in `&self.graph[u]`:
        //          ONLY traverse if `edge.cap > 0` AND `self.level[edge.to] == usize::MAX`!
        //          Set `self.level[edge.to] = self.level[u] + 1` and push `edge.to`.
    }

    /// Step B of each Dinic phase: push flow along shortest paths in the Level Graph.
    fn dfs_send_flow(&mut self, pos: usize, sink: usize, flow: usize) -> usize {
        if pos == sink {
            return flow;
        }

        // TODO 4: Current-Arc Optimization loop:
        //   `while self.iter[pos] < self.graph[pos].len()` {
        //       let idx = self.iter[pos];
        //       let edge = self.graph[pos][idx];
        //
        //       // Only follow edges that have remaining capacity AND move 1 level deeper:
        //       if edge.cap > 0 && self.level[pos] + 1 == self.level[edge.to] {
        //           let pushed = self.dfs_send_flow(edge.to, sink, flow.min(edge.cap));
        //           if pushed > 0 {
        //               // Update residual graph:
        //               //   forward edge loses `pushed` capacity
        //               //   reverse edge `self.graph[edge.to][edge.rev]` gains `pushed` capacity
        //               return pushed;
        //           }
        //       }
        //       // This edge cannot push any more flow in this phase -> advance `self.iter[pos]`!
        //       self.iter[pos] += 1;
        //   }
        //   0
        let _ = (pos, sink, flow);
        todo!("Implement DFS blocking flow with current-arc optimization");
    }

    /// Dinic's main loop: repeat (BFS -> Blocking Flow DFS) until sink is unreachable.
    fn max_flow(&mut self, source: usize, sink: usize) -> usize {
        let mut total_flow = 0;

        // TODO 5:
        //   loop {
        //       1. Run `self.bfs_get_level(source)`.
        //       2. If `self.level[sink] == usize::MAX`, no augmenting path exists -> `break`.
        //       3. Reset `self.iter.fill(0)` for the new level graph.
        //       4. Inner loop: repeatedly call `let f = self.dfs_send_flow(source, sink, usize::MAX);`
        //          - If `f == 0`, break (blocking flow for this phase is complete).
        //          - Otherwise, `total_flow += f`.
        //   }
        let _ = (source, sink, &mut total_flow);
        todo!("Implement Dinic outer BFS + inner DFS loop");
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
