use proconio::{input, marker::Chars};

const N1: usize = 1usize.wrapping_neg();
const D4: [(usize, usize); 4] = [(1, 0), (0, 1), (N1, 0), (0, N1)];

fn main() {
    input! {
        h: usize,
        w: usize,
        c: [Chars; h],
    }

    let mut max_cells: isize = -1;
    let mut visited: Vec<Vec<bool>> = vec![vec![false; w]; h];

    for i in 0..h {
        for j in 0..w {
            if c[i][j] == '.' {
                let res = dfs(i, j, i, j, 0, &c, &mut visited);
                max_cells = max_cells.max(res);
            }
        }
    }

    println!("{}", max_cells);
}

fn dfs(
    i0: usize,
    j0: usize,
    i: usize,
    j: usize,
    steps: usize,
    c: &[Vec<char>],
    visited: &mut [Vec<bool>],
) -> isize {
    if visited[i][j] {
        // Returned to the start cell after at least 3 moves (Condition 1)
        if i == i0 && j == j0 && steps >= 3 {
            return steps as isize;
        }
        return -1;
    }

    let h = c.len();
    let w = c[0].len();
    visited[i][j] = true;

    let mut best: isize = -1;
    for &(dy, dx) in &D4 {
        let next_y = i.wrapping_add(dy);
        let next_x = j.wrapping_add(dx);
        if next_y < h && next_x < w && c[next_y][next_x] == '.' {
            best = best.max(dfs(i0, j0, next_y, next_x, steps + 1, c, visited));
        }
    }

    visited[i][j] = false;
    best
}
