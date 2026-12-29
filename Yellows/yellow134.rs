use std::io::{self, Read};

struct Reader {
    input: Vec<u8>,
    index: usize,
}

impl Reader {
    fn new() -> Self {
        let mut input = String::new();
        io::stdin().read_to_string(&mut input).unwrap();

        Self {
            input: input.into_bytes(),
            index: 0,
        }
    }

    fn next<T: std::str::FromStr>(&mut self) -> T {
        while self.index < self.input.len() && self.input[self.index].is_ascii_whitespace() {
            self.index += 1;
        }

        let start = self.index;

        while self.index < self.input.len() && !self.input[self.index].is_ascii_whitespace() {
            self.index += 1;
        }

        std::str::from_utf8(&self.input[start..self.index])
            .unwrap()
            .parse()
            .ok()
            .unwrap()
    }
}

macro_rules! input {
    ($reader:expr, $name:ident : $t:ty) => {
        let $name: $t = $reader.next();
    };
    ($reader:expr, $n:ident : $nt:ty, $name:ident : [$t:ty; $len:expr]) => {
        let $n: $nt = $reader.next();
        let $name: Vec<$t> = (0..$len).map(|_| $reader.next::<$t>()).collect();
    };
}

struct Fenwick {
    data: Vec<usize>,
}

impl Fenwick {
    fn new(n: usize) -> Self {
        Self {
            data: vec![0; n + 1],
        }
    }

    fn add(&mut self, index: usize, val: usize) {
        let mut index = index + 1;
        while index < self.data.len() {
            self.data[index] += val;
            index += index & index.wrapping_neg();
        }
    }

    fn query(&self, index: usize) -> usize {
        let mut index = index + 1;
        let mut sum = 0;
        while index > 0 {
            sum += self.data[index];
            index -= index & index.wrapping_neg();
        }
        sum
    }
}

fn main() {
    let mut reader = Reader::new();
    input!(reader, n: usize, a: [usize; n]);
    let mut sorted_a: Vec<usize> = a.clone();
    sorted_a.sort();
    let mut fenwick = Fenwick::new(n);
    let mut n_inversed: u64 = 0;
    for i in 0..n {
        let index: usize = sorted_a.binary_search(&a[i]).unwrap();
        // Before inserting a[i], `i` elements have been processed.
        // fenwick.query(index) counts how many of them are <= a[i].
        n_inversed += (i - fenwick.query(index)) as u64;
        fenwick.add(index, 1);
    }
    println!("{}", n_inversed);
}
