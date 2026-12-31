use std::io::{self, Read};
// DSL_2_H - RMQ and RAQ
// Q. Range Add is the operation and Range sum is the query
// A. Lazy segment tree to handle range queries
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
    // recursive macro read values
    ($reader:expr, $($name:ident: $t:ty),+ $(,)?) => {
        $(let $name: $t = $reader.next();)+
    };
}

enum Query {
    Add {s: usize, t: usize, x: i64},
    Sum {s: usize, t: usize},
}

macro_rules! input_query {
    ($reader:expr) => {{
        let type_q: u8 = $reader.next();
        match type_q {
            0 => {
                input!($reader, s: usize, t: usize, x: i64);
                Query::Add {s, t, x}
            },
            1 => {
                input!($reader, s: usize, t: usize);
                Query::Sum {s, t}
            },
            _ => unreachable!(),
        }
    }};
}

trait LazyMonoid {
    type S: Copy; // Node
    type F: Copy; // Action

    fn e() -> Self::S;
    fn op(a: &Self::S, b: &Self::S) -> Self::S;
    fn id() -> Self::F;
    fn composition(new_f: &Self::F, old_f: &Self::F) -> Self::F;
    fn mapping(f: &Self::F, x: &Self::S) -> Self::S;
}

// The following structures are monoids
#[derive(Debug, Copy, Clone)]
struct Node {
    sum: i64,
    len: usize,
}

#[derive(Debug, Copy, Clone)]
struct Action(i64);

struct RangeAddRangeSum;

impl LazyMonoid for RangeAddRangeSum {
    type S = Node;
    type F = Action;

    fn e() -> Self::S {
        Node {sum: 0, len: 0}
    }

    fn op(a: &Self::S, b: &Self::S) -> Self::S {
        Node {sum: a.sum + b.sum, len: a.len + b.len}
    }

    fn id() -> Self::F {
        Action(0)
    }

    fn composition(new_f: &Self::F, old_f: &Self::F) -> Self::F {
        Action(new_f.0 + old_f.0)
    }

    fn mapping(f: &Self::F, x: &Self::S) -> Self::S {
        Node {sum: x.sum + f.0 * (x.len as i64), len: x.len}
    }
}

struct LazySegment<M: LazyMonoid> {
    size: usize,
    data: Vec<M::S>,
    lazy: Vec<M::F>,
}

impl<M: LazyMonoid> LazySegment<M> {
    fn from_slice(init: &[M::S]) -> Self {
        let n: usize = init.len();
        let size: usize = n.next_power_of_two();
        let mut data: Vec<M::S> = vec![M::e(); size << 1];
        let lazy: Vec<M::F> = vec![M::id(); size << 1];
        data[size..size + n].copy_from_slice(init);
        for k in (1..size).rev() {
            data[k] = M::op(&data[k << 1], &data[(k << 1) + 1]);
        }
        Self { size, data, lazy }
    }

    fn apply_node(&mut self, k: usize, f: &M::F) {
        // f := applied action
        // mapping(action, node)
        self.data[k] = M::mapping(f, &self.data[k]);
        if k < self.size {
            // composition(new_action, old_action)
            self.lazy[k] = M::composition(f, &self.lazy[k]);
        }
    }

    fn push(&mut self, k: usize) {
        // pass down the lazy values to children
        if k < self.size {
            let f = self.lazy[k];
            self.apply_node(k << 1, &f);
            self.apply_node((k << 1) + 1, &f);
            // set the lazy value of the current node to identity
            self.lazy[k] = M::id();
        }
    }

    fn apply_rec(&mut self, ql: usize, qr: usize, f: &M::F, k: usize, l: usize, r: usize) {
        if qr <= l || r <= ql {
            return;
        }
        if ql <= l && r <= qr {
            self.apply_node(k, f);
            return;
        }
        let mid: usize = (l + r) / 2;
        // set `lazy` values to children (lazy evaluation)
        self.push(k);
        self.apply_rec(ql, qr, f, k << 1, l, mid);
        self.apply_rec(ql, qr, f, (k << 1) + 1, mid, r);
        self.data[k] = M::op(&self.data[k << 1], &self.data[(k << 1) + 1]);
    }

    fn range_apply(&mut self, ql: usize, qr: usize, f: M::F) {
        // recursive function to set the lazy operations
        self.apply_rec(ql, qr, &f, 1, 0, self.size)
    }

    fn prod_rec(&mut self, ql: usize, qr: usize, k: usize, l: usize, r: usize) -> M::S {
        if qr <= l || r <= ql {
            return M::e();
        }
        if ql <= l && r <= qr {
            return self.data[k];
        }
        let mid: usize = (l + r) / 2;
        // set `lazy` values to children (lazy evaluation)
        self.push(k);
        let left: M::S = self.prod_rec(ql, qr, k << 1, l, mid);
        let right: M::S = self.prod_rec(ql, qr, (k << 1) + 1, mid, r);
        M::op(&left, &right)
    }

    fn range_prod(&mut self, ql: usize, qr: usize) -> M::S {
        // recursive function to get the sum on the given range
        self.prod_rec(ql, qr, 1, 0, self.size)
    }
}

fn main() {
    let mut reader = Reader::new();
    input!(reader, n: usize, q: usize);
    let init = vec![Node {sum: 0, len: 1}; n];
    let mut seg = LazySegment::<RangeAddRangeSum>::from_slice(&init);

    let mut results = String::new();

    for _ in 0..q {
        match input_query!(reader) {
            Query::Add { s, t, x } => {
                seg.range_apply(s, t, Action(x));
            }
            Query::Sum { s, t } => {
                results.push_str(&format!("{}\n", seg.range_prod(s, t).sum));
            }
        }
    }
    print!("{}", results);
}
