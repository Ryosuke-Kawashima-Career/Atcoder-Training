use proconio::{input, marker::Chars};

fn main() {
    input! {
        n: usize,
        s: Chars,
    }

    let k: usize = s.iter().filter(|&&c| c == '1').count();
    let mut ones_in_window: usize = s[..k].iter().filter(|&&c| c == '1').count();
    let mut max_ones: usize = ones_in_window;

    for i in k..n {
        if s[i] == '1' {
            ones_in_window += 1;
        }
        if s[i - k] == '1' {
            ones_in_window -= 1;
        }
        max_ones = max_ones.max(ones_in_window);
    }

    println!("{}", k - max_ones);
}
