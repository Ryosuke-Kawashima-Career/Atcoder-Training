use proconio::input;

fn main() {
    input! {a: usize, b: usize, x: usize, y: usize}
    let ans = a * x + b * y;
    println!("{}", ans);
}
