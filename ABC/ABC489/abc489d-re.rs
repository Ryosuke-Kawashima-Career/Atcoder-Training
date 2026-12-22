use proconio::{input, marker::Usize1};

fn main() {
    input! {n: usize, p: [Usize1; n]}

    // Key observation:
    // Model each person i as having a directed edge i -> A_i (a functional graph).
    // A person can receive A_i if and only if they belong to a cycle.
    // (If a non-cycle person t took A_t, everyone reachable from t would also
    //  be forced to take A_v, squeezing |S| people into |S| - 1 gifts.)
    //
    // Why doubling works:
    // Since N <= 2 * 10^5 < 2^20 (= 1,048,576), taking 2^20 steps from ANY
    // vertex guarantees landing on a cycle. Conversely, every cycle vertex is
    // landed on by some vertex on that cycle after 2^20 steps.
    // Thus, the cycle vertices are *exactly* the distinct values in doubling[20].

    // doubling[k][i] = vertex reached after 2^k steps starting from vertex i
    let mut doubling: Vec<Vec<usize>> = vec![vec![0; n]; 21];

    // Base case: 2^0 = 1 step
    for i in 0..n {
        doubling[0][i] = p[i];
    }

    // Transition: 2^k steps = 2^(k-1) steps, then another 2^(k-1) steps
    for phase in 1..=20 {
        for i in 0..n {
            doubling[phase][i] = doubling[phase - 1][doubling[phase - 1][i]];
        }
    }

    // Mark every vertex that appears as a destination after 2^20 steps
    let mut on_cycle = vec![false; n];
    for i in 0..n {
        on_cycle[doubling[20][i]] = true;
    }

    let ans = on_cycle.iter().filter(|&&x| x).count();
    println!("{}", ans);
}
