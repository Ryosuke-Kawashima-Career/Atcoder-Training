use proconio::input;
const LIMIT: usize = 5_000;
// Typical CP Problem 081
// Q. what is max team size that satisfies conditions that the difference between max and min values are within `k`
// A. binary search by minimum values + 2D prefix sum
fn main() {
    input! {n: usize, k: usize, ab: [(usize, usize); n]}
    let mut prefix: Vec<Vec<usize>> = vec![vec![0; LIMIT + 1]; LIMIT + 1];
    for &(val_a, val_b) in ab.iter() {
        let idx_a = usize::min(val_a, LIMIT);
        let idx_b = usize::min(val_b, LIMIT);
        prefix[idx_a][idx_b] += 1;
    }
    for i in 0..=LIMIT {
        for j in 0..=LIMIT {
            if i > 0 {
                prefix[i][j] += prefix[i - 1][j];
            }
            if j > 0 {
                prefix[i][j] += prefix[i][j - 1];
            }
            if i > 0 && j > 0 {
                prefix[i][j] -= prefix[i - 1][j - 1];
            }
        }
    }
    let mut max_team_size: usize = 0;
    for min_a in 1..=LIMIT {
        for min_b in 1..=LIMIT {
            let max_a = (min_a + k).min(LIMIT);
            let max_b = (min_b + k).min(LIMIT);
            let mut count = prefix[max_a][max_b];
            count -= prefix[min_a - 1][max_b];
            count -= prefix[max_a][min_b - 1];
            count += prefix[min_a - 1][min_b - 1];
            max_team_size = max_team_size.max(count);
        }
    }
    println!("{max_team_size}");
}
