use proconio::input;
use std::collections::VecDeque;

const N1: usize = 1usize.wrapping_neg();
const D4: [(usize, usize); 4] = [(N1, 0), (1, 0), (0, N1), (0, 1)];

fn main() {
    input! {
        n: usize,
        a: [[usize; n]; n],
    }

    let dist = bfs(&a);
    if dist[n - 1][n - 1] == usize::MAX {
        println!("-1");
    } else {
        println!("{}", dist[n - 1][n - 1]);
    }
}

fn bfs(a: &[Vec<usize>]) -> Vec<Vec<usize>> {
    let n = a.len();
    let mut dist = vec![vec![usize::MAX; n]; n];
    let mut queue = VecDeque::new();

    dist[0][0] = 1;
    queue.push_back((0, 0));

    while let Some((r, c)) = queue.pop_front() {
        let (r, c) = (r as usize, c as usize);
        let is_odd_step = (r + c) % 2 == 0;
        for &(dr, dc) in &D4 {
            let nr = r.wrapping_add(dr);
            let nc = c.wrapping_add(dc);
            if nr < n && nc < n && dist[nr][nc] == usize::MAX {
                let valid = if is_odd_step {
                    a[nr][nc] < a[r][c]
                } else {
                    a[nr][nc] > a[r][c]
                };
                if valid {
                    dist[nr][nc] = dist[r][c] + 1;
                    queue.push_back((nr, nc));
                }
            }
        }
    }

    dist
}
