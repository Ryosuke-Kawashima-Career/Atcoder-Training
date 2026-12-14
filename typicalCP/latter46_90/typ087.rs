use proconio::input;
const INF: i64 = 1_000_000_007;
fn main() {
    input! {n: usize, p: i64, k: usize, a: [[i64; n]; n]}
    let mut xl: i64 = 0;
    let mut xr: i64 = INF;
    while xr - xl > 1 {
        let x_mid: i64 = (xl + xr) / 2;
        if judge(x_mid, p, &a) <= k {
            xr = x_mid;
        } else {
            xl = x_mid;
        }
    }
    println!("{}", xr);
}

fn judge(x: i64, p: i64, a: &Vec<Vec<i64>>) -> usize {
    let n: usize = a.len();
    let mut dp: Vec<Vec<i64>> = vec![vec![INF; n]; n];
    for i in 0..n {
        for j in 0..n {
            if a[i][j] == -1 {
                dp[i][j] = x;
            } else {
                dp[i][j] = a[i][j];
            }
        }
    }
    for k in 0..n {
        for i in 0..n {
            for j in 0..n {
                if dp[i][k] != INF && dp[k][j] != INF {
                    dp[i][j] = dp[i][j].min(dp[i][k] + dp[k][j]);
                }
            }
        }
    }

    let mut count: usize = 0;
    for i in 0..n {
        for j in i + 1..n {
            if dp[i][j] <= p {
                count += 1;
            }
        }
    }
    return count;
}
