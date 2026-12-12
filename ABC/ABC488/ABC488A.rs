use proconio::{input, marker::Chars};

fn main() {
    input! {s: Chars, t: Chars, u: Chars}
    // let n: usize = u.len();
    if (u[0] == s[0] || u[0] == s[1]) && (u[1] == t[0] || u[1] == t[1]) {
        println!("Yes");
    } else {
        println!("No");
    }
}
