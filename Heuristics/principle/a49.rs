use std::io::{self, Read};
// Principle A49
// Q. Given operations (p_i, q_i, r_i) add 1 or sub 1 for 20 times. Get the maximum values of the number of elements == 0
// A. Beam Search
const N: usize = 20;

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
enum Action {
    Add,
    Sub,
    None,
}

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
    ($reader:expr, $name:ident : [($t1:ty, $t2:ty, $t3:ty); $n:expr]) => {
        let $name: Vec<($t1, $t2, $t3)> = (0..$n)
            .map(|_| {
                (
                    $reader.next::<$t1>(),
                    $reader.next::<$t2>(),
                    $reader.next::<$t3>(),
                )
            })
            .collect();
    };
}

#[derive(Debug, Clone, Copy)]
struct Node {
    /// True cumulative problem score (total count of zeros after each step).
    score: i64,
    /// Heuristic evaluation used to rank candidates in the beam.
    eval: i64,
    states: [i64; N],
    last_move: Action,
    last_rank: usize,
}

impl Node {
    /// Heuristic evaluation: smaller sum of |X_j| keeps elements close to 0,
    /// making future zero counts easier to maximize.
    fn evaluate(states: &[i64; N], score: i64) -> i64 {
        let abs_sum: i64 = states.iter().map(|x| x.abs()).sum();
        score - abs_sum
    }

    fn next_node(&self, action: Action, indices: (usize, usize, usize), rank: usize) -> Self {
        let (p, q, r) = indices;
        let mut states = self.states;
        match action {
            Action::Add => {
                states[p] += 1;
                states[q] += 1;
                states[r] += 1;
            }
            Action::Sub => {
                states[p] -= 1;
                states[q] -= 1;
                states[r] -= 1;
            }
            Action::None => {}
        }
        let zeros = states.iter().filter(|&&x| x == 0).count() as i64;
        let score = self.score + zeros;
        let eval = Self::evaluate(&states, score);
        Self {
            score,
            eval,
            states,
            last_move: action,
            last_rank: rank,
        }
    }
}

struct Solver {
    beams: Vec<Vec<Node>>,
    operations: Vec<(usize, usize, usize)>,
    beam_size: usize,
}

impl Solver {
    fn new(pqr: &[(usize, usize, usize)], beam_size: usize) -> Self {
        let operations: Vec<(usize, usize, usize)> =
            pqr.iter().map(|&(p, q, r)| (p - 1, q - 1, r - 1)).collect();
        let t = operations.len();

        let mut beams: Vec<Vec<Node>> = vec![Vec::new(); t + 1];
        beams[0].push(Node {
            score: 0,
            eval: 0,
            states: [0; N],
            last_move: Action::None,
            last_rank: 0,
        });

        Self {
            beams,
            operations,
            beam_size,
        }
    }

    fn beam_search(&mut self) {
        let t = self.operations.len();
        for step in 1..=t {
            let op = self.operations[step - 1];
            let prev = &self.beams[step - 1];
            let mut next_beam = Vec::with_capacity(prev.len() * 2);

            for (rank, node) in prev.iter().enumerate() {
                next_beam.push(node.next_node(Action::Add, op, rank));
                next_beam.push(node.next_node(Action::Sub, op, rank));
            }

            next_beam
                .sort_unstable_by(|a, b| b.eval.cmp(&a.eval).then_with(|| b.score.cmp(&a.score)));
            next_beam.truncate(self.beam_size);
            self.beams[step] = next_beam;
        }
    }

    fn solve(&mut self) -> Vec<Action> {
        self.beam_search();
        let t = self.operations.len();

        // Pick the final node with the highest TRUE score, not just heuristic eval.
        let mut rank = self.beams[t]
            .iter()
            .enumerate()
            .max_by_key(|&(_, node)| node.score)
            .map(|(i, _)| i)
            .unwrap();

        // Backtrack through (last_move, last_rank) to recover the action sequence.
        let mut actions = Vec::with_capacity(t);
        for step in (1..=t).rev() {
            let node = &self.beams[step][rank];
            actions.push(node.last_move);
            rank = node.last_rank;
        }
        actions.reverse();
        actions
    }
}

fn main() {
    let mut reader = Reader::new();
    let t: usize = reader.next();
    input!(reader, pqr: [(usize, usize, usize); t]);
    let mut solver = Solver::new(&pqr, 500);
    let answer = solver.solve();
    for action in answer {
        match action {
            Action::Add => println!("A"),
            Action::Sub => println!("B"),
            Action::None => {}
        }
    }
}
