use proconio::input;
const TYPES: usize = 26;
const BEAM_WIDTH: usize = 100;
// Note that days are 1-indexed.
struct Node {
    last_lank: usize,
    contest_type: usize,
}

struct Solver {
    days: usize,
    constants: Vec<i64>,
    satisfactions: Vec<Vec<i64>>,
    // [day][rank]
    beams: Vec<Vec<Node>>,
}

impl Solver {
    fn new(c: &[i64], s: &Vec<Vec<i64>>) -> Self {
        let days = s.len();
        let constants = c.to_vec();
        let satisfactions = s.clone();
        let beams = vec![];
        Self {
            days,
            constants,
            satisfactions,
            beams,
        }
    }

    fn get_score(&self, mut current_day: usize, mut current_rank: usize) -> i64 {
        let mut score: i64 = 0;
        // Get the history of the past decisions like LinkedList
        let mut current_node: &Node = &self.beams[current_day][current_rank];
        while current_day > 0 {
            score += self.get_contest_score(current_day, current_rank, current_node.contest_type);
            let prev_rank: usize = self.beams[current_day][current_node.last_rank].last_rank;
            let prev_node: &Node = &self.beams[current_day][prev_rank];
            current_node = prev_node;
            current_day -= 1;
            current_rank = prev_rank;
        }
        score += self.get_contest_score(current_day, current_rank, current_node.contest_type);
        score
    }

    fn get_contest_score(
        &self,
        current_day: usize,
        mut current_rank: usize,
        contest_type: usize,
    ) -> i64 {
        // Sub function of `get_score`
        let mut penalty: i64 = 0;
        let mut last_day: usize = 0;
        for day in 1..=current_day {
            if self.beams[day - 1][current_rank].contest_type == contest_type {
                last_day = day;
            }
            penalty += self.constants[contest_type] * (day - last_day) as i64;
        }
        -penalty
    }

    fn seed(&mut self) {
        // greedy algorithm to get the contest to hold
        // With a beam search implementation
        for day in 1..=self.days {
            let mut max_score: i64 = i64::MIN;
            let mut max_contest: usize = 0;
            for contest_type in 0..TYPES {
                // Choose the type which can yield the highest score.
                let score: i64 = self.get_score(day, 0, contest_type);
                if max_score < score {
                    max_score = score;
                    max_contest = contest_type;
                }
            }
        }
    }

    fn solve(&self) -> Vec<usize> {
        let mut result: Vec<usize> = Vec::new();
        let mut currnet_rank: usize = 0;
        let mut currnet_node: &Node = &self.beams[self.days][0];
        let mut current_day: usize = self.days;
        while current_day > 0 {
            result.push(currnet_node.contest_type);
            let prev_rank: usize = currnet_node.last_rank;
            let prev_node: &Node = &self.beams[current_day - 1][prev_rank];
            currnet_node = prev_node;
            current_day -= 1;
            currnet_rank = prev_rank;
        }
        result
    }
}

fn main() {
    input! {d: usize, c: [i64; TYPES], s: [[i64; TYPES]; d]}
    let solver = Solver::new(&c, &s);
    let ans: Vec<usize> = solver.solve();
    for &contest in ans.iter() {
        println!("{}", contest + 1);
    }
}
