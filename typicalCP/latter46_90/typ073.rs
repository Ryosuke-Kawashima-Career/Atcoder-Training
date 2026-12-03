use proconio::{input, marker::Usize1};
const MOD: usize = 1_000_000_007;
// Tree DP
fn main() {
    input! {n: usize, c: [char; n], ab: [(Usize1, Usize1); n-1]}
    let mut tree: Vec<Vec<usize>> = vec![vec![]; n];
    for &(a, b) in ab.iter() {
        tree[a].push(b);
        tree[b].push(a);
    }
    // dp[pos][a or b or both] := the number of cases in the subtree rooted at pos where its parent is a or b
    let mut dp: Vec<Vec<usize>> = vec![vec![0; 3]; n];
    run_dp(0, usize::MAX, &mut dp, &tree, &c);
    println!("{}", dp[0][2] % MOD);
}

fn run_dp(
    v: usize,
    parent: usize,
    dp: &mut Vec<Vec<usize>>,
    tree: &Vec<Vec<usize>>,
    colors: &Vec<char>,
) {
    // val1 := the product of (dp[next][a] + dp[next][ab])
    // val2 := the product of (dp[next][a] + dp[next][b] + 2 * dp[next][ab])
    let mut val1: usize = 1;
    let mut val2: usize = 1;
    for &next in tree[v].iter() {
        if next == parent {
            continue;
        }
        run_dp(next, v, dp, tree, colors);
        match colors[v] {
            'a' => {
                val1 *= (dp[next][0] + dp[next][2]) % MOD;
                val2 *= (dp[next][0] + dp[next][1] + 2 * dp[next][2]) % MOD;
            }
            'b' => {
                val1 *= (dp[next][1] + dp[next][2]) % MOD;
                val2 *= (dp[next][0] + dp[next][1] + 2 * dp[next][2]) % MOD;
            }
            _ => {
                unreachable!()
            }
        }
    }
    match colors[v] {
        'a' => {
            dp[v][0] = val1 % MOD;
            dp[v][2] = (val2 + MOD - val1) % MOD;
        }
        'b' => {
            dp[v][1] = val1 % MOD;
            dp[v][2] = (val2 + MOD - val1) % MOD;
        }
        _ => {
            unreachable!()
        }
    }
}
