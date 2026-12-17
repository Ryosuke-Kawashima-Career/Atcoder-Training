use proconio::{input, marker::Chars};
fn main() {
    input! {n: usize, s: Chars}
    let mut count_t: usize = 0;
    let mut count_a: usize = 0;
    let win_num: usize = (n + 1) / 2;
    for i in 0..n {
        match s[i] {
            'T' => count_t += 1,
            'A' => count_a += 1,
            _ => unreachable!(),
        }
        if count_t >= win_num {
            println!("T");
            return;
        }
        if count_a >= win_num {
            println!("A");
            return;
        }
    }
}
