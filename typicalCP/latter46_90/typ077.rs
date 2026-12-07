use proconio::input;
use std::collections::{BTreeMap, VecDeque};

const D8: [(i64, i64); 8] = [
    (1, 0),
    (1, 1),
    (0, 1),
    (-1, 1),
    (-1, 0),
    (-1, -1),
    (0, -1),
    (1, -1),
];
const UNREACHED: usize = usize::MAX;

#[allow(dead_code)] // The BFS and DFS TODOs will read these fields.
struct Edge {
    to: usize,
    cap: usize,
    rev: usize,
}

struct Dinic {
    graph: Vec<Vec<Edge>>,
    level: Vec<usize>,
    iter: Vec<usize>,
}

impl Dinic {
    fn new(vertex_count: usize) -> Self {
        Self {
            graph: (0..vertex_count).map(|_| Vec::new()).collect(),
            level: vec![UNREACHED; vertex_count],
            iter: vec![0; vertex_count],
        }
    }

    // This network only adds edges between distinct vertices.
    // Return the forward edge's index in graph[from] for matching recovery.
    fn add_edge(&mut self, from: usize, to: usize, cap: usize) -> usize {
        let forward_index = self.graph[from].len();
        let reverse_index = self.graph[to].len();
        self.graph[from].push(Edge {
            to,
            cap,
            rev: reverse_index,
        });
        self.graph[to].push(Edge {
            to: from,
            cap: 0,
            rev: forward_index,
        });
        forward_index
    }

    #[allow(unused_variables)]
    fn build_levels(&mut self, source: usize, sink: usize) -> bool {
        self.level.fill(UNREACHED);
        self.level[source] = 0;
        let mut queue = VecDeque::from([source]);

        // Run BFS on edges with positive residual capacity.
        // Set level[to] when enqueuing it for the first time.
        // Return whether the sink's level was reached.
        while let Some(curr_node) = queue.pop_front() {
            for edge in self.graph[curr_node].iter() {
                if self.level[edge.to] == UNREACHED && edge.cap > 0 {
                    self.level[edge.to] = self.level[curr_node] + 1;
                    queue.push_back(edge.to);
                }
            }
        }

        self.level[sink] != UNREACHED
    }

    #[allow(unused_variables)]
    fn send_flow(&mut self, from: usize, sink: usize, limit: usize) -> usize {
        if from == sink {
            return limit;
        }

        // Try edges starting at iter[from]. Follow only edges with
        // positive capacity and level[to] == level[from] + 1.
        // Copy (to, cap, rev) out of the edge before borrowing self recursively.
        // On success, subtract the sent flow from the forward capacity and add
        // it to the reverse capacity. Advance iter[from] past ineligible edges
        // and edges whose recursive call returned zero.
        // Return zero after exhausting the outgoing edges.
        while self.iter[from] < self.graph[from].len() {
            let index = self.iter[from];
            let (to, cap, rev) = (
                self.graph[from][index].to,
                self.graph[from][index].cap,
                self.graph[from][index].rev,
            );
            if self.level[to] == self.level[from] + 1 && cap > 0 {
                let bottleneck = limit.min(cap);
                let pushed = self.send_flow(to, sink, bottleneck);
                if pushed > 0 {
                    self.graph[from][index].cap -= pushed;
                    self.graph[to][rev].cap += pushed;
                    return pushed;
                }
            }
            self.iter[from] += 1;
        }
        0
    }

    fn max_flow(&mut self, source: usize, sink: usize) -> usize {
        let mut total = 0;
        while self.build_levels(source, sink) {
            self.iter.fill(0);
            loop {
                let sent = self.send_flow(source, sink, usize::MAX);
                if sent == 0 {
                    break; // The level graph is blocked. Rebuild the levels.
                }
                total += sent;
            }
        }
        total
    }

    #[allow(unused_variables)]
    fn matched_direction(&self, plane: usize, candidates: &[(usize, usize)]) -> usize {
        // Find the saved forward edge carrying one unit of flow.
        // Every candidate started at capacity 1. What does capacity 0 mean now?
        // Return its saved direction, which is already numbered from 1 to 8.
        for &(edge_index, direction) in candidates.iter() {
            if self.graph[plane][edge_index].cap == 0 {
                return direction;
            }
        }
        unreachable!()
    }
}

fn judge(
    t: i64,
    starts: &[(i64, i64)],
    target_positions: &BTreeMap<(i64, i64), usize>,
) -> Option<Vec<usize>> {
    let n = starts.len();
    // Planes are 0..n, destinations are n..2*n, then source and sink.
    let source = 2 * n;
    let sink = source + 1;
    let mut flow = Dinic::new(sink + 1);
    let mut candidates = vec![Vec::new(); n];

    for i in 0..n {
        flow.add_edge(source, i, 1);
        flow.add_edge(n + i, sink, 1);
    }

    for (i, &(ax, ay)) in starts.iter().enumerate() {
        for (direction, &(dx, dy)) in D8.iter().enumerate() {
            let endpoint = (ax + t * dx, ay + t * dy);
            if let Some(&j) = target_positions.get(&endpoint) {
                let edge_index = flow.add_edge(i, n + j, 1);
                candidates[i].push((edge_index, direction + 1));
            }
        }
    }

    if flow.max_flow(source, sink) != n {
        return None;
    }
    Some(
        candidates
            .iter()
            .enumerate()
            .map(|(i, edges)| flow.matched_direction(i, edges))
            .collect(),
    )
}

fn main() {
    input! {n: usize, t: i64, axy: [(i64, i64); n], bxy: [(i64, i64); n]}
    let target_positions = bxy
        .into_iter()
        .enumerate()
        .map(|(j, position)| (position, j))
        .collect();

    if let Some(directions) = judge(t, &axy, &target_positions) {
        println!("Yes");
        let line = directions.iter().map(usize::to_string).collect::<Vec<_>>();
        println!("{}", line.join(" "));
    } else {
        println!("No");
    }
}
