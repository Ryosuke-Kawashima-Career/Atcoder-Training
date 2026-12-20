use proconio::input;
#[derive(Debug, Clone)]
struct Edge {
    to: usize,
    cap: i64,
    rev_idx: usize,
}
struct Dinic {
    graph: Vec<Vec<Edge>>,
    level: Vec<usize>,
    iter: Vec<usize>,
}
impl Dinic {
    fn new(n: usize) -> Self {
        Self {
            graph: vec![vec![]; n],
            level: vec![0; n],
            iter: vec![0; n],
        }
    }
    fn add_edge(&mut self, from: usize, to: usize, cap: i64) {
        let from_len = self.graph[from].len();
        let to_len = self.graph[to].len();
        self.graph[from].push(Edge {
            to,
            cap,
            rev_idx: to_len,
        });
        self.graph[to].push(Edge {
            to: from,
            cap: 0,
            rev_idx: from_len,
        });
    }
    fn bfs(&mut self, s: usize) -> bool {
        self.level.fill(0);
        let mut q = std::collections::VecDeque::new();
        self.level[s] = 1;
        q.push_back(s);
        while let Some(v) = q.pop_front() {
            for e in &self.graph[v] {
                if e.cap > 0 && self.level[e.to] == 0 {
                    self.level[e.to] = self.level[v] + 1;
                    q.push_back(e.to);
                }
            }
        }
        self.level[self.graph.len() - 1] > 0
    }
    fn dfs(&mut self, v: usize, t: usize, f: i64) -> i64 {
        if v == t {
            return f;
        }
        for i in self.iter[v]..self.graph[v].len() {
            let e = self.graph[v][i].clone();
            if e.cap > 0 && self.level[v] < self.level[e.to] {
                let d = self.dfs(e.to, t, f.min(e.cap));
                if d > 0 {
                    self.graph[v][i].cap -= d;
                    self.graph[e.to][e.rev_idx].cap += d;
                    return d;
                }
            }
        }
        self.iter[v] = self.graph[v].len();
        0
    }
    fn max_flow(&mut self, s: usize, t: usize) -> i64 {
        let mut flow = 0;
        while self.bfs(s) {
            self.iter.fill(0);
            loop {
                let f = self.dfs(s, t, i64::MAX);
                if f == 0 {
                    break;
                }
                flow += f;
            }
        }
        flow
    }
}
struct Solver {
    n: usize,
    red: Vec<(i64, i64)>,
    blue: Vec<(i64, i64)>,
    dinic: Dinic,
}
impl Solver {
    fn new(n: usize, red: Vec<(i64, i64)>, blue: Vec<(i64, i64)>) -> Self {
        let mut dinic = Dinic::new(2 * n + 2);
        let s = 2 * n;
        let t = 2 * n + 1;
        for i in 0..n {
            dinic.add_edge(s, i, 1);
            dinic.add_edge(i + n, t, 1);
        }
        for i in 0..n {
            for j in 0..n {
                if red[i].0 < blue[j].0 && red[i].1 < blue[j].1 {
                    dinic.add_edge(i, j + n, 1);
                }
            }
        }
        Self {
            n,
            red,
            blue,
            dinic,
        }
    }
    fn solve(&mut self) -> i64 {
        let s = 2 * self.n;
        let t = 2 * self.n + 1;
        self.dinic.max_flow(s, t)
    }
}
fn main() {
    input! { n: usize, ab: [(i64, i64); n], cd: [(i64, i64); n]}
    let mut solver = Solver::new(n, ab, cd);
    println!("{}", solver.solve());
}
