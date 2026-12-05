use proconio::input;

fn main() {
    input! {a: i64, b: i64}
    if b >= 2 * a {
        println!("-1");
        return;
    }
    let mut ans: i64 = 1;
    let mut pow2: i64 = 2;
    while (2 * a - b) * pow2 < 2 * a {
        ans += 1;
        pow2 *= 2;
    }
    println!("{}", ans);
}
