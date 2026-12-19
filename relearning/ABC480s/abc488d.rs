use proconio::{input, marker::Usize1};

struct Solver {
    n: usize,
    graph: Vec<Vec<usize>>,
    rev_graph: Vec<Vec<usize>>,
    in_deg: Vec<usize>,
}

impl Solver {
    fn new(p: &Vec<usize>) -> Self {
        let n: usize = p.len();
        let mut graph: Vec<Vec<usize>> = vec![vec![]; n];
        let mut rev_graph: Vec<Vec<usize>> = vec![vec![]; n];
        let mut in_deg: Vec<usize> = vec![0; n];

        for (i, &j) in p.iter().enumerate() {
            graph[i].push(j);
            rev_graph[j].push(i);
            in_deg[j] += 1;
        }

        Self {
            n,
            graph,
            rev_graph,
            in_deg,
        }
    }

    fn kahn_topological(&mut self) {
        let mut queue: std::collections::VecDeque<usize> = std::collections::VecDeque::new();
        // calculating the indegrees of each node
        for v in 0..self.n {
            if self.in_deg[v] == 0 {
                queue.push_back(v);
            }
        }
        // peeling the number of incomin edges for the graph structure (excluding the cycle edges)
        while let Some(curr) = queue.pop_front() {
            for &next in self.graph[curr].iter() {
                self.in_deg[next] -= 1;
                if self.in_deg[next] == 0 {
                    queue.push_back(next);
                }
            }
        }
    }

    fn solve(&mut self) -> usize {
        let mut result: usize = 0;
        let mut visited: Vec<bool> = vec![false; self.n];

        for start in 0..self.n {
            if self.in_deg[start] == 0 || visited[start] {
                continue;
            }
            // trace the cycle
            let mut cycle = Vec::new();
            let mut curr = start;
            while !visited[curr] {
                visited[curr] = true;
                cycle.push(curr);
                // This is a functional graph.
                curr = self.graph[curr][0];
            }

            // 2. Reverse BFS into the cycles
            let length: usize = cycle.len();
            let mut phase_counts = vec![0; length];
            let mut queue = std::collections::VecDeque::new();
            for (idx, &v) in cycle.iter().enumerate() {
                phase_counts[idx] += 1;
                queue.push_back((v, idx));
            }
            // reverse BFS inti the cycles to calculate the number of nodes in each phase
            while let Some((u, phase)) = queue.pop_front() {
                let prev_phase = (phase + length - 1) % length;
                for &prev in &self.rev_graph[u] {
                    if !visited[prev] {
                        visited[prev] = true;
                        phase_counts[prev_phase] += 1;
                        queue.push_back((prev, prev_phase));
                    }
                }
            }
            for cnt in phase_counts {
                result += cnt * cnt.saturating_sub(1) / 2;
            }
        }

        result
    }
}

fn main() {
    input! {n: usize, p: [Usize1; n]}
    let mut solver = Solver::new(&p);
    let ans = solver.solve();
    println!("{}", ans);
}
