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
        // TODO 1: Base case — if `self.cur_perm.len() == self.n`,
        //         we found a complete valid permutation!
        //         Push `self.cur_perm.clone()` to `self.answers` and return `true`.

        // TODO 2: Cycle check — if `self.zero_indeg.is_empty()`,
        //         no vertex can be placed next, meaning the graph has a cycle.
        //         Return `false` immediately to abort the entire search.

        // TODO 3: Branch over available vertices in `self.zero_indeg`.
        //         Loop `i` over `(0..self.zero_indeg.len()).rev()`:
        //         - If `self.answers.len() == self.k`, return `true` (we have enough!).
        //         - Pick `u = self.zero_indeg.swap_remove(i)` (O(1) removal!) and push `u` to `self.cur_perm`.
        //         - For each `&v` in `&self.graph[u]`:
        //             decrement `self.indeg[v]`; if it becomes 0, push `v` to `self.zero_indeg`
        //             and count how many vertices were added (`added += 1`).
        //         - Recurse: `if !self.dfs() { return false; }`
        //         - Backtrack (undo in O(deg(u))!):
        //             1. Pop `added` elements from `self.zero_indeg`.
        //             2. Increment `self.indeg[v]` back for each `&v` in `&self.graph[u]`.
        //             3. Pop `u` from `self.cur_perm`.
        //             4. Push `u` back to `self.zero_indeg` and swap index `i` with the last index
        //                so `self.zero_indeg` is restored to its exact state before this iteration.

        todo!("Implement Kahn + Backtracking DFS for Typical90 071");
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

    // TODO 4: If `solver.answers.len() < k`, print "-1".
    //         Otherwise, print each permutation in `solver.answers` as 1-indexed
    //         space-separated integers (one permutation per line).
}
