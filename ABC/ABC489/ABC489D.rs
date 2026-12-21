use proconio::{input, marker::Usize1};

struct SCC {
    graph: Vec<Vec<usize>>,
    rev_graph: Vec<Vec<usize>>,
}

impl SCC {
    fn new(graph: &Vec<Vec<usize>>) -> Self {
        let n: usize = graph.len();
        let mut rev_graph: Vec<Vec<usize>> = vec![vec![]; n];
        for v in 0..n {
            for &next in &graph[v] {
                rev_graph[next].push(v);
            }
        }
        Self {
            graph: graph.clone(),
            rev_graph,
        }
    }
    fn dfs(&self, v: usize, visited: &mut Vec<bool>, order: &mut Vec<usize>) {
        if visited[v] {
            return;
        }
        visited[v] = true;
        for &next in self.graph[v].iter() {
            self.dfs(next, visited, order);
        }
        order.push(v);
    }
    fn dfs_rev(&self, v: usize, visited: &mut Vec<bool>, cluster: &mut Vec<usize>) {
        if visited[v] {
            return;
        }
        visited[v] = true;
        cluster.push(v);
        for &next in &self.rev_graph[v] {
            self.dfs_rev(next, visited, cluster);
        }
    }
    fn get_clusters(&self) -> Vec<Vec<usize>> {
        let mut n: usize = self.graph.len();
        let mut visited: Vec<bool> = vec![false; n];
        let mut order: Vec<usize> = vec![];
        for v in 0..n {
            if !visited[v] {
                self.dfs(v, &mut visited, &mut order);
            }
        }
        let mut rev_visited: Vec<bool> = vec![false; n];
        let mut clusters: Vec<Vec<usize>> = vec![];
        // Reverse the order of the backward traversal
        for &v in order.iter().rev() {
            let mut cluster: Vec<usize> = vec![];
            if !rev_visited[v] {
                self.dfs_rev(v, &mut rev_visited, &mut cluster);
            }
            clusters.push(cluster);
        }
        return clusters;
    }
}

fn main() {
    input! {n: usize, a: [Usize1; n]}
    let mut graph: Vec<Vec<usize>> = vec![vec![]; n];
    for v in 0..n {
        graph[v].push(a[v]);
    }
    let scc = SCC::new(&graph);
    let clusters: Vec<Vec<usize>> = scc.get_clusters();
    let mut ans: usize = 0;
    for cluster in clusters {
        if cluster.len() > 0 {
            ans += cluster.len();
        }
    }
    println!("{}", ans);
}
