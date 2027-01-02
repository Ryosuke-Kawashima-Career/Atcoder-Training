use proconio::input;
const TYPES: usize = 26;

struct Solver {
    days: usize,
    constants: Vec<i64>,
    satisfactions: Vec<Vec<i64>>,
}

impl Solver {
    fn new(c: &[i64], s: &Vec<Vec<i64>>) -> Self {
        let days = s.len();
        let constants = c.to_vec();
        let satisfactions = s.clone();
        Self {
            days,
            constants,
            satisfactions,
        }
    }

    fn get_score(&self, current_day: usize, contests: &[usize]) -> i64 {
        let mut score: i64 = 0;
        for (d, &t) in contests.iter().take(current_day).enumerate() {
            score += self.satisfactions[d][t];
        }
        for contest_type in 0..TYPES {
            score += self.get_contest_score(current_day, contests, contest_type);
        }
        score
    }

    fn get_contest_score(
        &self,
        current_day: usize,
        contests: &[usize],
        contest_type: usize,
    ) -> i64 {
        let mut penalty: i64 = 0;
        let mut last_day: usize = 0;
        for day in 1..=current_day {
            if contests[day - 1] == contest_type {
                last_day = day;
            }
            penalty += self.constants[contest_type] * (day - last_day) as i64;
        }
        -penalty
    }

    fn seed(&self) -> Vec<usize> {
        // greedy algorithm to get the contest to hold
        let mut result: Vec<usize> = Vec::with_capacity(self.days);
        for day in 1..=self.days {
            let mut max_score: i64 = i64::MIN;
            let mut max_contest: usize = 0;
            for contest_type in 0..TYPES {
                result.push(contest_type);
                let score: i64 = self.get_score(day, &result);
                result.pop();
                if max_score < score {
                    max_score = score;
                    max_contest = contest_type;
                }
            }
            result.push(max_contest);
        }
        result
    }

    fn solve(&self) -> Vec<usize> {
        self.seed()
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
