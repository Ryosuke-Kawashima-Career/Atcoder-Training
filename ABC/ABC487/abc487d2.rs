use proconio::input;
// ABC487D
// Q. Move the points of s twice the most.
// A. judge it is possible to make the pattern of `t`.
fn main() {
    input! {
        n: usize,
        m: usize,
        mut s: [(i64, i64); n],
        mut t: [(i64, i64); m],
    }
    s.sort_unstable();
    t.sort_unstable();
    let mut moved: Vec<(i64, i64)> = Vec::new();
    for i in 0..n {
        moved.push((s[i].0 + t[0].0 - s[0].0, s[i].1 + t[0].1 - s[0].1));
        moved.push((
            s[i].0 + t[m - 1].0 - s[n - 1].0,
            s[i].1 + t[m - 1].1 - s[n - 1].1,
        ));
    }
    moved.sort_unstable();
    moved.dedup();
    if moved.len() != m {
        println!("-1");
        return;
    }
    for i in 0..m {
        if t[i] != moved[i] {
            println!("-1");
            return;
        }
    }
    println!("2");
    println!("{} {}", t[0].0 - s[0].0, t[0].1 - s[0].1);
    println!("{} {}", t[m - 1].0 - s[n - 1].0, t[m - 1].1 - s[n - 1].1);
}
