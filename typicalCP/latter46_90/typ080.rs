use proconio::input;
// Typical Problem 80
// Q. What is the number of numbers which have non-zero values for the output of AND operation with a[i]
// A. DP + Inclusion-Exclusion theorem (PIE)
// This idea can be valuable if it is easy to get the number of values which do not satisfy ANY conditions.
fn main() {
    input! {n: usize, d: usize, a: [usize; n]}
    let mut count: usize = 0;
    let bits: usize = 1 << n;
    // count the number of violations
    for bit in 0..bits {
        let mut occupied_bits: usize = 0;
        let mut conditions: usize = 0;
        // Register the place where the digit should be zero to violate all the values in a[i].
        for i in 0..n {
            if bit >> i & 1 == 1 {
                occupied_bits |= a[i];
                conditions += 1;
            }
        }
        let mut free_digits: usize = 0;
        for digit in 0..d {
            // if not unoccupied
            if (occupied_bits >> digit & 1) == 0 {
                free_digits += 1;
            }
        }
        if conditions % 2 == 0 {
            count += 1 << free_digits;
        } else {
            count -= 1 << free_digits;
        }
    }
    println!("{}", count);
}
