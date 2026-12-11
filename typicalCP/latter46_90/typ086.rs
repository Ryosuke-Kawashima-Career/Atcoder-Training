use proconio::{input, marker::Usize1};
const MOD: usize = 1_000_000_007;
const N_DIGITS: usize = 60;
// the answer is independent of each digit.
fn main() {
    input! {n: usize, q: usize, xyzw: [(Usize1, Usize1, Usize1, usize); q]}

    let mut count: usize = 1;
    for digit in 0..N_DIGITS {
        let mut count_digit: usize = 0;
        for bit in (0..1 << n) {
            let mut all_satisfied: bool = true;
            for &(x, y, z, w) in xyzw.iter() {
                let xb = (bit >> x) & 1;
                let yb = (bit >> y) & 1;
                let zb = (bit >> z) & 1;
                let wb = (bit >> w) & 1;
                if xb | yb | zb != wb {
                    all_satisfied = false;
                }
            }
            if all_satisfied {
                count_digit += 1;
            }
        }
        count *= count_digit;
        count %= MOD;
    }
    println!("{}", count % MOD);
}
