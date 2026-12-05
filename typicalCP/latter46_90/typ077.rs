use proconio::input;
use std::collections::BTreeMap;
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
struct Edge {
    to: usize,
    cap: i64,
    rev: usize,
}
struct Dinic {
    graph: Vec<Vec<Edge>>,
    level: Vec<usize>,
    iter: Vec<usize>,
}
impl Dinic {
    fn new(n: usize) -> Self {
        let mut graph: Vec<Vec<Edge>> = vec![Vec::new(); n];
        Dinic { graph }
    }
    fn add_edge(&mut self, from: usize, to: usize, cap: usize) {
        let e1: Edge = Edge {
            to,
            cap,
            rev: self.graph[to].len(),
        };
        let e2: Edge = Edge {
            to: from,
            cap: 0,
            rev: self.graph[from].len(),
        };
        self.graph[from].push(e1);
        self.graph[to].push(e2);
    }
    fn bfs_get_level(&mut self, source: usize, sink: usize) -> bool {
        // reachable from the source to the sink
        self.level = vec![usize::MAX; self.graph.len()];
    }
    fn dfs_send_flow(&mut self, source: usize, sink: usize, incoming_flow: i64) -> i64 {
        // send the as much flow as possible to the sink
    }
    fn get_max_flow(&mut self, source: usize, sink: usize) -> i64 {
        // keep calling bfs_get_level and dfs_send_flow until no more flow can be sent
        let mut max_flow: i64 = 0;
        while self.bfs_get_level(source, sink) {
            self.iter = vec![0; self.graph.len()];
            loop {
                let flow: i64 = self.dfs_send_flow(source, sink, i64::MAX);
                if flow == 0 {
                    break;
                }
                max_flow += flow;
            }
        }
        return max_flow;
    }
}
fn main() {
    input! {n: usize, t: i64, axy: [(i64, i64); n], bxy: [(i64, i64); n]}
    let target_positions: BTreeMap<(i64, i64), usize> = bxy
        .iter()
        .cloned()
        .enumerate()
        .map(|(i, (x, y))| ((x, y), i))
        .collect();
    let (exist, directions) = judge(t, &axy, &target_positions);
    if !exist {
        println!("No");
        return;
    }
    println!("Yes");
    for i in 0..n {
        print!("{} ", directions[i]);
    }
    println!();
}

fn judge(
    t: i64,
    axy: &Vec<(i64, i64)>,
    target_positions: &HashMap<(i64, i64), usize>,
) -> (bool, Vec<i64>) {
    let n = axy.len();
    let mut directions = vec![8; n];
    let mut reachables: Vec<Vec<(i64, i64)>> = vec![vec![]; n];
    for i in 0..n {
        let (ax, ay) = axy[i];
        for dir in 0..8 {
            let dx: i64 = D8[dir].0;
            let dy: i64 = D8[dir].1;
            let next_ax: i64 = ax + t * dx;
            let next_ay: i64 = ay + t * dy;
            reachables[i].push((next_ax, next_ay));
        }
    }
    for &(bx, by) in bxy.iter() {
        for dir in 0..8 {}
    }
}
