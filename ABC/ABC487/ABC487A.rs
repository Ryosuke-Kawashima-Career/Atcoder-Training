use proconio::input;

fn main() {
    input! {a: usize, b: usize}
    let american: usize = a * 254;
    let brazillian: usize = b * 100;
    if american > brazillian {
        println!("A");
    } else {
        println!("B");
    }
}
