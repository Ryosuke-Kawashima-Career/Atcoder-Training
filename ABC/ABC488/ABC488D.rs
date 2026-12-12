use proconio::{input, marker::Usize1};
use std::collections::VecDeque;

fn main() {
    input! {
        n: usize,
        p: [Usize1; n],
    }

    let mut indeg = vec![0usize; n];
    let mut rev = vec![vec![]; n];
    for i in 0..n {
        indeg[p[i]] += 1;
        rev[p[i]].push(i);
    }

    // Peel off tree vertices using Kahn's algorithm; remaining vertices with indeg > 0 form the cycles
    let mut queue = VecDeque::new();
    for i in 0..n {
        if indeg[i] == 0 {
            queue.push_back(i);
        }
    }
    while let Some(u) = queue.pop_front() {
        let v = p[u];
        indeg[v] -= 1;
        if indeg[v] == 0 {
            queue.push_back(v);
        }
    }

    let mut visited_cycle = vec![false; n];
    let mut ans: u64 = 0;

    for start in 0..n {
        if indeg[start] == 0 || visited_cycle[start] {
            continue;
        }

        // Trace the cycle starting at `start`
        let mut cycle = Vec::new();
        let mut cur = start;
        while !visited_cycle[cur] {
            visited_cycle[cur] = true;
            cycle.push(cur);
            cur = p[cur];
        }

        let len = cycle.len();
        let mut cnt = vec![0u64; len];

        // BFS backwards into trees rooted at each cycle vertex
        let mut depth_queue = VecDeque::new();
        for (idx, &root) in cycle.iter().enumerate() {
            depth_queue.push_back((root, 0usize));
            while let Some((u, depth)) = depth_queue.pop_front() {
                let rem = (idx + len - (depth % len)) % len;
                cnt[rem] += 1;
                for &prev in &rev[u] {
                    if indeg[prev] == 0 {
                        depth_queue.push_back((prev, depth + 1));
                    }
                }
            }
        }

        for &c in &cnt {
            ans += c * c.saturating_sub(1) / 2;
        }
    }

    println!("{}", ans);
}
