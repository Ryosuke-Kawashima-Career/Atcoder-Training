use proconio::input;
const TYPES: usize = 26;
const BEAM_WIDTH: usize = 100;
// Note that days are 1-indexed.

// State holds information to calculate the score
#[derive(Clone)]
struct State {
    score: i64,
    daily_penalty: i64,
    // last days of the contests
    last: [usize; TYPES],
}

// One move
#[derive(Clone, Copy)]
struct Candidate {
    score: i64,
    // 1 day's penalty (Not cumulative)
    daily_penalty: i64,
    // the rank of the parent node (in the previous day)
    parent: usize,
    contest: usize,
}

struct Solver {
    // input values
    days: usize,
    constants: Vec<i64>,
    satisfactions: Vec<Vec<i64>>,
    sum_c: i64,
    // [day][rank]: stores surviving candidates for path reconstruction
    beams: Vec<Vec<Candidate>>,
}

impl Solver {
    fn new(c: &[i64], s: &[Vec<i64>]) -> Self {
        let days = s.len();
        let constants = c.to_vec();
        let satisfactions = s.to_vec();
        let sum_c = constants.iter().sum();
        let beams = vec![vec![]; days + 1];
        Self {
            days,
            constants,
            satisfactions,
            sum_c,
            beams,
        }
    }

    fn get_daily_penalty(&self, day: usize, state: &State, curr_type: usize) -> i64 {
        // Penalty is subtracted for curr_type since it was chosen (last day has been updated)
        state.daily_penalty + self.sum_c
            - self.constants[curr_type] * (day - state.last[curr_type]) as i64
    }

    fn seed(&mut self) -> usize {
        // Rolling beam stores only the current day's states (saves memory).
        let mut beam: Vec<State> = vec![State {
            score: 0,
            daily_penalty: 0,
            last: [0; TYPES],
        }];

        for day in 1..=self.days {
            // beam: [types][days]
            let mut candidates: Vec<Candidate> = Vec::with_capacity(beam.len() * TYPES);
            for (parent, state) in beam.iter().enumerate() {
                for curr_type in 0..TYPES {
                    // Calculate the change by the day's action
                    let next_daily_penalty = self.get_daily_penalty(day, state, curr_type);
                    let next_score =
                        state.score + self.satisfactions[day - 1][curr_type] - next_daily_penalty;
                    candidates.push(Candidate {
                        score: next_score,
                        daily_penalty: next_daily_penalty,
                        parent,
                        contest: curr_type,
                    });
                }
            }

            // Guard against day 1 where candidates.len() (26) < BEAM_WIDTH (100).
            if candidates.len() > BEAM_WIDTH {
                candidates.select_nth_unstable_by(BEAM_WIDTH, |a, b| b.score.cmp(&a.score));
                // Choose Top Nth
                candidates.truncate(BEAM_WIDTH);
            }

            // candidates.len() == beam.len() * TYPES
            let mut next_beam: Vec<State> = Vec::with_capacity(candidates.len());
            for cand in &candidates {
                let mut next_last = beam[cand.parent].last;
                next_last[cand.contest] = day;
                next_beam.push(State {
                    score: cand.score,
                    daily_penalty: cand.daily_penalty,
                    last: next_last,
                });
            }

            self.beams[day] = candidates;
            beam = next_beam;
        }

        // select_nth_unstable_by does not guarantee index 0 is the maximum.
        beam.iter()
            .enumerate()
            .max_by_key(|&(_, s)| s.score)
            .map(|(i, _)| i)
            .unwrap_or(0)
    }

    fn solve(&mut self) -> Vec<usize> {
        let mut best_idx = self.seed();
        let mut result: Vec<usize> = Vec::with_capacity(self.days);
        for curr_day in (1..=self.days).rev() {
            let node = self.beams[curr_day][best_idx];
            result.push(node.contest);
            best_idx = node.parent;
        }
        result.reverse();
        result
    }
}

fn main() {
    input! {d: usize, c: [i64; TYPES], s: [[i64; TYPES]; d]}
    let mut solver = Solver::new(&c, &s);
    let ans: Vec<usize> = solver.solve();
    for &contest in ans.iter() {
        println!("{}", contest + 1);
    }
}
