use proconio::{input, marker::Usize1};
use std::collections::VecDeque;
// ABC488 Problem D
// Q. Person i moves to position p[i]
// A. Note that this graph is a functional graph(out-degree=1), so each person can move to reachable rooms within n operations.
// Calculate the number of clusters by a toplogical sort.
fn main() {
    input! {
        n: usize,
        p: [Usize1; n],
    }
    let (indeg, rev_graph) = kahn_topological(&p);
    let counts = get_cycles(&p, &indeg, &rev_graph);
    let mut ans: usize = 0;
    for count in counts.iter() {
        for c in count.iter() {
            ans += c * (c.saturating_sub(1)) / 2;
        }
    }
    println!("{}", ans);
}

fn kahn_topological(p: &Vec<usize>) -> (Vec<usize>, Vec<Vec<usize>>) {
    let n: usize = p.len();
    let mut indeg: Vec<usize> = vec![0; n];
    let mut rev_graph: Vec<Vec<usize>> = vec![vec![]; n];
    for i in 0..n {
        indeg[p[i]] += 1;
        rev_graph[p[i]].push(i);
    }
    let mut queue: VecDeque<usize> = VecDeque::new();
    for v in 0..n {
        if indeg[v] == 0 {
            queue.push_back(v);
        }
    }
    while let Some(curr) = queue.pop_front() {
        indeg[p[curr]] -= 1;
        if indeg[p[curr]] == 0 {
            queue.push_back(p[curr]);
        }
    }
    return (indeg, rev_graph);
}

fn get_cycles(
    graph: &Vec<usize>,
    indeg: &Vec<usize>,
    rev_graph: &Vec<Vec<usize>>,
) -> Vec<Vec<usize>> {
    let n: usize = indeg.len();
    let mut visited: Vec<bool> = vec![false; n];
    let mut counts: Vec<Vec<usize>> = Vec::new();
    for start in 0..n {
        if !visited[start] && indeg[start] == 0 {
            let mut cycle: Vec<usize> = Vec::new();
            let mut curr = start;
            while !visited[curr] {
                visited[curr] = true;
                cycle.push(curr);
                curr = graph[curr];
            }
            let mut count: Vec<usize> = vec![0; cycle.len()];
            let mut depth_queue = VecDeque::new();
            for (idx, &root) in cycle.iter().enumerate() {
                depth_queue.push_back((root, idx));
                while let Some((curr, depth)) = depth_queue.pop_front() {
                    let rem: usize = (idx + cycle.len() - (depth % cycle.len())) % cycle.len();
                    count[rem] += 1;
                    for &prev in &rev_graph[curr] {
                        if indeg[prev] == 0 {
                            depth_queue.push_back((prev, depth + 1));
                        }
                    }
                }
            }
            counts.push(count);
        }
    }
    return counts;
}
