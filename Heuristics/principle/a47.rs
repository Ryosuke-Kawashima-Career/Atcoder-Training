enum Action {
    Add,
    Sub,
}
struct Reader {}

impl Reader {}

struct Solver {
    numbers: Vec<i64>,
    beams: Vec<Vec<Record>>,
    operations: Vec<(usize, usize, usize)>,
}

impl Solver {
    fn new(t: usize, pqr: &Vec<(usize, usize, usize)>) -> Self {
        let mut operations: Vec<(usize, usize, usize)> = Vec::new();
        for &(p, q, r) in pqr.iter() {
            operations.push((p - 1, q - 1, r - 1));
        }
    }
}

fn main() {
    let mut reader = Reader::new();
    let t: usize = reader.int();
    input! {pqr: [[(usize, usize, usize); t]]}
}
