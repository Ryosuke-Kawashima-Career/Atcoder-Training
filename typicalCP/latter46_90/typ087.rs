use proconio::input;

fn main() {
    input! {
        n: usize,
        p: i64,
        k: usize,
        a: [[i64; n]; n],
    }

    // For all X >= p + 1, no path of cost <= p can use any `-1` edge,
    // so judge(X) is constant and equal to judge(p + 1).
    let cnt_inf = judge(p + 1, p, &a);
    if cnt_inf == k {
        println!("Infinity");
        return;
    }
    if cnt_inf > k {
        println!("0");
        return;
    }

    // Now cnt_inf < k (which also guarantees k >= 1).
    // Since judge(X) is monotonically non-increasing:
    //   left  = smallest X >= 1 with judge(X) <= k
    //   right = smallest X >= 1 with judge(X) <= k - 1
    // Valid X with judge(X) == k are exactly [left, right).
    let left = lower_bound(k, p, &a);
    let right = lower_bound(k - 1, p, &a);
    println!("{}", right - left);
}

/// Returns the smallest integer X in [1, p + 1] such that judge(X, p, a) <= target.
fn lower_bound(target: usize, p: i64, a: &[Vec<i64>]) -> i64 {
    let mut xl: i64 = 0;
    let mut xr: i64 = p + 1;
    while xr - xl > 1 {
        let x_mid = xl + (xr - xl) / 2;
        if judge(x_mid, p, a) <= target {
            xr = x_mid;
        } else {
            xl = x_mid;
        }
    }
    xr
}

fn judge(x: i64, p: i64, a: &[Vec<i64>]) -> usize {
    let n: usize = a.len();
    let mut dp: Vec<Vec<i64>> = vec![vec![0; n]; n];
    for i in 0..n {
        for j in 0..n {
            dp[i][j] = if a[i][j] == -1 { x } else { a[i][j] };
        }
    }
    for k in 0..n {
        for i in 0..n {
            for j in 0..n {
                dp[i][j] = dp[i][j].min(dp[i][k] + dp[k][j]);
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
    count
}
