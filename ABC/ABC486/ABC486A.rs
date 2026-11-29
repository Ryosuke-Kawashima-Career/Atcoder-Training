use proconio::input;

fn main() {
    input! {n: usize, s: String}
    let s: Vec<char> = s.chars().collect();
    for i in 0..n {
        match s[i] {
            'A' => print!("Alpha "),
            'B' => print!("Bravo "),
            'C' => print!("Charlie "),
            _ => unreachable!(),
        }
    }
}
