use proconio::input;
// AGC004B
// Q. Find the minimum time to get all the color of slimes.
// A. Brute force and Rotation
struct Solver {
    // k := the number of spells to change the colors of all the slimes the player has
    x: i64,
    get_time: Vec<i64>,
    best: Vec<i64>,
}
impl Solver {
    fn new(x: i64, a: &[i64]) -> Self {
        Self {
            x,
            get_time: a.to_vec(),
            best: a.to_vec(),
        }
    }
    fn solve(&mut self) -> i64 {
        let n: usize = self.best.len();
        let mut sum: i64 = self.best.iter().sum();
        let mut result: i64 = sum;
        for k in 1..n {
            for i in 0..n {
                // Color shifts by +k mod N becomes color `i`
                let cand: i64 = self.get_time[(i + n - k) % n];
                if cand < self.best[i] {
                    sum -= self.best[i] - cand;
                    self.best[i] = cand;
                }
            }
            let total = (k as i64) * self.x + sum;
            result = result.min(total);
        }
        return result;
    }
}

fn main() {
    input! {n: usize, x: i64, a: [i64; n]}
    let mut solver = Solver::new(x, &a);
    let ans = solver.solve();
    println!("{}", ans);
}
