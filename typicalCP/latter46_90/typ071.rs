use proconio::{input, marker::Usize1};

// Typical90 Problem 071: Fuzzy Priority
// Key insight: Kahn's Algorithm (in-degree topological sort) + Backtracking DFS.
// In a DAG, every branch reaches a valid topological order (no dead ends!),
// so stopping after K leaves takes O(K * (N + M)) time.

struct Solver {
    n: usize,
    k: usize,
    graph: Vec<Vec<usize>>,
    indeg: Vec<usize>,
    zero_indeg: Vec<usize>, // vertices currently having indeg == 0
    cur_perm: Vec<usize>,
    answers: Vec<Vec<usize>>,
}

impl Solver {
    fn new(n: usize, k: usize, ab: &[(usize, usize)]) -> Self {
        let mut graph = vec![vec![]; n];
        let mut indeg = vec![0; n];
        for &(a, b) in ab {
            graph[a].push(b);
            indeg[b] += 1;
        }
        let zero_indeg: Vec<usize> = (0..n).filter(|&v| indeg[v] == 0).collect();
        Self {
            n,
            k,
            graph,
            indeg,
            zero_indeg,
            cur_perm: Vec::with_capacity(n),
            answers: Vec::with_capacity(k),
        }
    }

    // Returns `false` if a cycle is detected (no topological order exists).
    fn dfs(&mut self) -> bool {
        if self.cur_perm.len() == self.n {
            self.answers.push(self.cur_perm.clone());
            return true;
        }
        if self.zero_indeg.is_empty() {
            return false;
        }

        // permutation
        for i in (0..self.zero_indeg.len()).rev() {
            if self.answers.len() == self.k {
                return true;
            }
            let u = self.zero_indeg.swap_remove(i);
            self.cur_perm.push(u);
            let mut added: usize = 0;
            for &v in &self.graph[u] {
                self.indeg[v] -= 1;
                if self.indeg[v] == 0 {
                    self.zero_indeg.push(v);
                    added += 1;
                }
            }
            if !self.dfs() {
                return false;
            }
            let current_len = self.zero_indeg.len();
            self.zero_indeg.truncate(current_len - added);
            for &v in &self.graph[u] {
                self.indeg[v] += 1;
            }
            self.zero_indeg.push(u);
            let last = self.zero_indeg.len() - 1;
            self.zero_indeg.swap(i, last);
            self.cur_perm.pop();
        }
        true
    }
}

fn main() {
    input! {
        n: usize,
        m: usize,
        k: usize,
        ab: [(Usize1, Usize1); m],
    }

    let mut solver = Solver::new(n, k, &ab);
    solver.dfs();

    if solver.answers.len() < k {
        println!("-1");
    } else {
        for perm in solver.answers.iter() {
            println!(
                "{}",
                perm.iter()
                    .map(|&x| (x + 1).to_string())
                    .collect::<Vec<String>>()
                    .join(" ")
            );
        }
    }
}
