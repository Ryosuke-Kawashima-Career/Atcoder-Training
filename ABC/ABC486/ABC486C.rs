use proconio::{input, marker::Chars};
use std::collections::BTreeSet;
fn main() {
    input!{n: usize, k: usize, s: Chars}
    let mut chosen_indices: BTreeSet<usize> = BTreeSet::new();
    for i in 0..n {
        if s[i] == 'o' {
            chosen_indices.insert(i);
        }
    }
    let mut count: usize = 0;

    while let Some(chosen_index) = chosen_indices.pop_first() {
        count += 1;
        let mut curr = chosen_index + k;
        while chosen_indices.remove(&curr) {
            curr += k;
        }
    }
    println!("{}", count);
}
