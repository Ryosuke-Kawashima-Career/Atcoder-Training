use proconio::{input, marker::Chars};

fn main() {
    input! {w: usize, s1: Chars, s2: Chars}
    // bit search for each column
    let mut dp: [usize; 3] = [0; 3];
    for i in 0..w {
        let mut next_dp: [usize; 3] = [0; 3];
        next_dp[0] = dp[0].max(dp[1]).max(dp[2]);
        next_dp[1] = if s1[i] == '.' {
            dp[0].max(dp[2]) + 1
        } else {
            0
        };
        next_dp[2] = if s2[i] == '.' {
            dp[0].max(dp[1]) + 1
        } else {
            0
        };
        dp = next_dp;
    }
    let ans: usize = *dp.iter().max().unwrap();
    println!("{}", ans);
}
