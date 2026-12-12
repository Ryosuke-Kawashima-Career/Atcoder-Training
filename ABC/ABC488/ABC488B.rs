use proconio::{input, marker::Chars};

fn main() {
    input! {s: Chars}
    let n: usize = s.len();
    let mut count: Vec<usize> = vec![0; 26];
    for i in 0..n {
        count[s[i] as usize - 'a' as usize] += 1;
    }
    for alpha in 0..26 {
        if count[alpha] > 0 {
            let alpha_char = (alpha as u8 + 'a' as u8) as char;
            print!("{}", alpha_char);
        }
    }
    println!("");
}
