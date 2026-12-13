use proconio::{input, marker::Chars};

fn main() {
    input! {n: usize, s: Chars}
    let mut ones: usize = 0;
    for i in 0..n {
        if s[i] == '1' {
            ones += 1;
        }
    }
    let mut prefix_ones: Vec<usize> = vec![0; n + 1];
    for i in 0..n {
        if s[i] == '1' {
            prefix_ones[i + 1] = prefix_ones[i] + 1;
        } else {
            prefix_ones[i + 1] = prefix_ones[i];
        }
    }
    let mut min_moves: usize = n + 1;
    for start in 0..=n - ones {
        let num_of_ones = prefix_ones[start + ones] - prefix_ones[start];
        let num_of_zeros = ones - num_of_ones;
        min_moves = min_moves.min(num_of_zeros);
    }
    println!("{}", min_moves);
}
