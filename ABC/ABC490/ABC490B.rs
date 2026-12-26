use proconio::input;

fn main() {
    input! {n: usize, a: [usize; n], b: [usize; n]}
    let mut ans: usize = 0;
    for start in 0..n {
        let mut count: usize = 0;
        for i in 0..n {
            if a[i] == b[(i + start) % n] {
                count += 1;
            }
        }
        ans = ans.max(count);
    }
    println!("{}", ans);
}
