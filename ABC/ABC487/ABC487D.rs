use proconio::input;

fn main() {
    input! {
        n: usize,
        m: usize,
        s: [(i64, i64); n],
        mut t: [(i64, i64); m],
    }

    let s_min = *s.iter().min().unwrap();
    let s_max = *s.iter().max().unwrap();
    let t_min = *t.iter().min().unwrap();
    let t_max = *t.iter().max().unwrap();

    let k1 = (t_min.0 - s_min.0, t_min.1 - s_min.1);
    let k2 = (t_max.0 - s_max.0, t_max.1 - s_max.1);

    let mut painted: Vec<(i64, i64)> = Vec::with_capacity(2 * n);
    for &(r, c) in &s {
        painted.push((r + k1.0, c + k1.1));
        painted.push((r + k2.0, c + k2.1));
    }
    painted.sort_unstable();
    painted.dedup();

    t.sort_unstable();

    if painted == t {
        if k1 == k2 {
            println!("1");
            println!("{} {}", k1.0, k1.1);
        } else {
            println!("2");
            println!("{} {}", k1.0, k1.1);
            println!("{} {}", k2.0, k2.1);
        }
    } else {
        println!("-1");
    }
}
