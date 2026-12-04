use proconio::{input, marker::Chars};
// Typical Problem 074
// Q. Convert a -> b, b -> a at one index, and then change [0.. i) into the rotation of a,b,c.
// Find the maximum number of possible operations
// A. 1: Experiment for special cases (only one 'b', the others are 'a's) 2: Find the conserved quantities
fn main() {
    input! {n: usize, s: Chars}
    let potential: usize = s
        .iter()
        .map(|c| encode(*c))
        .enumerate()
        .map(|(i, digit)| digit * 2usize.pow(i as u32))
        .sum();
    println!("{}", potential);
}

fn encode(c: char) -> usize {
    match c {
        'a' => 0,
        'b' => 1,
        'c' => 2,
        _ => unreachable!(),
    }
}
