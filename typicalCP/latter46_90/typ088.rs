use proconio::{input, marker::Usize1};

struct Solver {
    n: usize,
    a: Vec<usize>,
    graph: Vec<Vec<usize>>,
    banned: Vec<usize>,
    cur_set: Vec<usize>,
    seen: Vec<Option<Vec<usize>>>,
    result: Option<(Vec<usize>, Vec<usize>)>,
}

impl Solver {
    fn new(n: usize, a: Vec<usize>, xy: &[(usize, usize)]) -> Self {
        let mut graph = vec![vec![]; n];
        for &(x, y) in xy {
            // Since x < y, picking x bans y for later steps
            graph[x].push(y);
        }
        let max_sum: usize = a.iter().sum();
        Self {
            n,
            a,
            graph,
            banned: vec![0; n],
            cur_set: Vec::with_capacity(n),
            seen: vec![None; max_sum + 1],
            result: None,
        }
    }

    fn dfs(&mut self, pos: usize, cur_sum: usize) {
        if self.result.is_some() {
            return;
        }
        if pos == self.n {
            if cur_sum == 0 {
                return; // Both subsets must be non-empty
            }
            if let Some(first) = self.seen[cur_sum].take() {
                self.result = Some((first, self.cur_set.clone()));
            } else {
                self.seen[cur_sum] = Some(self.cur_set.clone());
            }
            return;
        }

        // Option 1: Do not pick card `pos`
        self.dfs(pos + 1, cur_sum);
        if self.result.is_some() {
            return;
        }

        // Option 2: Pick card `pos` (only if not banned by an earlier chosen card)
        if self.banned[pos] == 0 {
            self.cur_set.push(pos);
            for &next in &self.graph[pos] {
                self.banned[next] += 1;
            }

            self.dfs(pos + 1, cur_sum + self.a[pos]);

            for &next in &self.graph[pos] {
                self.banned[next] -= 1;
            }
            self.cur_set.pop();
        }
    }
}

fn print_subset(subset: &[usize]) {
    println!("{}", subset.len());
    let line = subset
        .iter()
        .map(|&idx| (idx + 1).to_string())
        .collect::<Vec<_>>()
        .join(" ");
    println!("{}", line);
}

fn main() {
    input! {
        n: usize,
        q: usize,
        a: [usize; n],
        xy: [(Usize1, Usize1); q],
    }

    let mut solver = Solver::new(n, a, &xy);
    solver.dfs(0, 0);

    let (first, second) = solver.result.expect("Problem guarantees a solution exists");
    print_subset(&first);
    print_subset(&second);
}
