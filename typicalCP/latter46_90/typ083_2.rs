use proconio::{input, marker::Usize1};
use std::io::{self, BufWriter, Write};

fn main() {
    input! {
        n: usize,
        m: usize,
        ab: [(Usize1, Usize1); m],
        q: usize,
        xy: [(Usize1, usize); q],
    }

    let mut colors: Vec<usize> = vec![1; n];
    let mut graph: Vec<Vec<usize>> = vec![vec![]; n];
    for &(a, b) in &ab {
        graph[a].push(b);
        graph[b].push(a);
    }
    for v in 0..n {
        graph[v].sort_unstable();
    }

    let stdout = io::stdout();
    let mut out = BufWriter::new(stdout.lock());

    let block_size = ((q as f64).sqrt() as usize).max(1);
    for ql in (0..q).step_by(block_size) {
        let qr = (ql + block_size).min(q);

        // Phase 1: Answer each query in [ql, qr) using the block-start snapshot `colors`
        //          plus any earlier queries in the same block that affect `x`.
        for query_idx in ql..qr {
            let x = xy[query_idx].0;
            let mut curr_color = colors[x];
            for k in ql..query_idx {
                let prev_x = xy[k].0;
                if x == prev_x || graph[x].binary_search(&prev_x).is_ok() {
                    curr_color = xy[k].1;
                }
            }
            writeln!(out, "{}", curr_color).unwrap();
        }

        // Phase 2: Flush the block into `colors`.
        //          Only apply the LAST query for each distinct vertex `x` in [ql, qr),
        //          so total neighbor iterations across the whole block is <= 2M.
        for query_idx in ql..qr {
            let (x, y) = xy[query_idx];
            let is_last = (query_idx + 1..qr).all(|k| xy[k].0 != x);
            if is_last {
                colors[x] = y;
                for &nb in &graph[x] {
                    colors[nb] = y;
                }
            }
        }
    }
}
