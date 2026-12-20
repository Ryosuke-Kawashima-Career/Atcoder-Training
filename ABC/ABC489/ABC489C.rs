use proconio::input;

fn main() {
    // lr: available time (left..=right) and se: Start and Ending
    input! {n: usize, q: usize, lr: [(i64, i64); n], se: [(i64, i64); q]}
    let mut ends: Vec<i64> = Vec::new();
    let mut starts: Vec<i64> = Vec::new();
    for i in 0..n {
        ends.push(lr[i].1);
        starts.push(lr[i].0);
    }
    ends.sort();
    starts.sort();
    for query_idx in 0..q {
        let (target_start, target_end) = se[query_idx];
        let left: usize = ends.partition_point(|&x| x <= target_start);
        let right: usize = n - starts.partition_point(|&x| x < target_end);
        println!("{}", left + right);
    }
}
