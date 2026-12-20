use proconio::{input, marker::Chars};
use std::collections::VecDeque;
/* Memo for AOJ 0365
Flip the neighboring parts
Lexical order (prefix is smaller)
BIT for calculating the number of decisive factors
 */
struct Fenwick {
    data: Vec<isize>,
}
impl Fenwick {
    fn new(n: usize) -> Self {
        let mut data: Vec<isize> = vec![0; n + 1];
        Self { data }
    }
    fn add(&mut self, mut idx: usize, val: isize) {
        while idx < self.data.len() {
            self.data[idx] += val;
            idx += idx & (idx.wrapping_neg());
        }
    }
    fn query(&mut self, mut idx: usize) -> isize {
        let mut result: isize = 0;
        while idx > 0 {
            result += self.data[idx];
            idx -= idx & (idx.wrapping_neg());
        }
        result
    }
}
struct Solver {
    s: Vec<char>,
    fenwick: Fenwick,
}
impl Solver {
    fn new(s: Vec<char>) -> Self {
        let mut fenwick = Fenwick::new(s.len());
        Self { s, fenwick }
    }
    fn solve(&mut self, mut k: usize) -> String {
        let n: usize = self.s.len();
        let mut pos = vec![VecDeque::new(); 26];
        // registering the letters from the most critical alphabets
        for (i, &c) in self.s.iter().enumerate() {
            pos[((c as u8) - b'a') as usize].push_back(i);
        }
        // Moving the lexicographically most critical letters into the leftmost position possible.
        let mut result = String::with_capacity(n);
        // Checking the indexes of the given string
        for _ in 0..n {
            // checking the most critical letters in the lexicographical order.
            for ch in 0..26 {
                if let Some(&idx) = pos[ch].front() {
                    let cost = idx - self.fenwick.query(idx) as usize;
                    if cost <= k {
                        k -= cost;
                        result.push(self.s[idx]);
                        // add 1 to the index of the given string
                        self.fenwick.add(idx + 1, 1);
                        pos[ch].pop_front();
                        break;
                    }
                }
            }
        }
        return result;
    }
}
fn main() {
    input! { s: Chars, k: usize }
    let mut solver = Solver::new(s);
    let ans = solver.solve(k);
    println!("{}", ans);
}
