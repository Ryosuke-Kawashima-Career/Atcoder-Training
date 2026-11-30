use proconio::input;
// check each axis separately
fn main() {
    input! {n: usize, xy: [(i64, i64); n]}
    let mut x_coord: Vec<i64> = Vec::new();
    let mut y_coord: Vec<i64> = Vec::new();
    for i in 0..n {
        x_coord.push(xy[i].0);
        y_coord.push(xy[i].1);
    }
    x_coord.sort();
    y_coord.sort();
    let x_med: i64 = x_coord[n / 2];
    let y_med: i64 = y_coord[n / 2];
    let mut ans: i64 = 0;
    for i in 0..n {
        ans += (xy[i].0 - x_med).abs();
        ans += (xy[i].1 - y_med).abs();
    }
    println!("{}", ans);
}
