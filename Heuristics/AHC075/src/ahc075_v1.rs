use std::io::{self, Read};
use std::time::Instant;

const MAX_CARDS: usize = 60;
const LIMIT: u64 = 1 << 20;
// Wall-clock budget for the whole search (AtCoder machines are slower than
// a dev box, so leave headroom under the judge's limit).
const TIME_LIMIT: f64 = 1.80;
// Secondary, deterministic ceiling: keeps a pathological input from
// overshooting if the clock is read rarely.
const WORK_CAP: u64 = 40_000_000;

// Each subset of the scaled cards contributes one full block of sums from
// the binary cards. Shifted cards add translated copies of those blocks.
struct Distribution {
    binary_cards: usize,
    unit_weights: Vec<usize>,
    block_size: u64,
    shifted_weights: Vec<u64>,
    offsets: Vec<u64>, // Positions within a block where the count per sum changes.
    total_weight: u64,
    cumulative: Vec<u64>,
    slopes: Vec<u64>,
}

impl Distribution {
    fn new(binary_cards: usize, unit_weights: Vec<usize>, shifted_weights: &[u64]) -> Self {
        let block_size = 1 << binary_cards;
        let mut ways = vec![1_u64];
        for &weight in &unit_weights {
            let old_len = ways.len();
            ways.resize(old_len + weight, 0);
            for sum in (0..old_len).rev() {
                ways[sum + weight] += ways[sum];
            }
        }
        let total_weight = ways.len() as u64 * block_size - 1 + shifted_weights.iter().sum::<u64>();
        let mut shifts = vec![0];
        for &weight in shifted_weights {
            let len = shifts.len();
            for index in 0..len {
                shifts.push(shifts[index] + weight);
            }
        }
        let mut offsets: Vec<_> = shifts.iter().map(|shift| shift % block_size).collect();
        offsets.sort_unstable();
        offsets.dedup();
        let mut cumulative = vec![0];
        let mut slopes = Vec::new();
        if shifted_weights.is_empty() {
            for count in ways {
                slopes.push(count);
                cumulative.push(cumulative.last().unwrap() + count * block_size);
            }
        } else {
            for block in 0..=total_weight / block_size {
                for (index, &start) in offsets.iter().enumerate() {
                    let end = offsets.get(index + 1).copied().unwrap_or(block_size);
                    let sum = block * block_size + start;
                    let slope = shifts
                        .iter()
                        .filter_map(|&shift| sum.checked_sub(shift))
                        .filter_map(|remainder| ways.get((remainder / block_size) as usize))
                        .sum();
                    slopes.push(slope);
                    cumulative.push(cumulative.last().unwrap() + slope * (end - start));
                }
            }
        }
        Self {
            binary_cards,
            unit_weights,
            block_size,
            shifted_weights: shifted_weights.to_vec(),
            offsets,
            total_weight,
            cumulative,
            slopes,
        }
    }

    fn size(&self) -> usize {
        self.binary_cards + self.unit_weights.len() + self.shifted_weights.len()
    }

    fn total_count(&self) -> u64 {
        *self.cumulative.last().unwrap()
    }

    fn total_weight(&self) -> u64 {
        self.total_weight
    }

    fn count(&self, threshold: u64) -> u64 {
        if threshold >= self.total_weight {
            return self.total_count();
        }
        let block = (threshold / self.block_size) as usize;
        let offset = threshold % self.block_size;
        let index = match self.offsets.len() {
            1 => 0,
            2 => usize::from(offset >= self.offsets[1]),
            _ => self.offsets.partition_point(|&start| start <= offset) - 1,
        };
        let segment = block * self.offsets.len() + index;
        self.cumulative[segment] + (offset - self.offsets[index] + 1) * self.slopes[segment]
    }

    fn count_length(&self, length: u64) -> u64 {
        if length == 0 {
            0
        } else {
            self.count(length - 1)
        }
    }

    // A length L represents a cutoff of L - 1. Length zero accepts no subsets.
    fn floor_length(&self, count: u64) -> u64 {
        if count >= self.total_count() {
            return self.total_weight() + 1;
        }
        let segment = self.cumulative.partition_point(|&v| v <= count) - 1;
        let start = (segment / self.offsets.len()) as u64 * self.block_size
            + self.offsets[segment % self.offsets.len()];
        start + (count - self.cumulative[segment]) / self.slopes[segment]
    }

    fn weights(&self) -> impl Iterator<Item = u64> + '_ {
        (0..self.binary_cards)
            .map(|bit| 1 << bit)
            .chain(
                self.unit_weights
                    .iter()
                    .map(move |&w| w as u64 * self.block_size),
            )
            .chain(self.shifted_weights.iter().copied())
    }
}

struct Deadline {
    start: Instant,
    limit: f64,
    work_cap: u64,
}

impl Deadline {
    // Deterministic work budget first so the result never depends on machine
    // load; the wall clock is only a safety net.
    fn out_of_budget(&self, work: u64) -> bool {
        work > self.work_cap || self.start.elapsed().as_secs_f64() > self.limit
    }
}

struct Answer {
    error: u64,
    threshold: u64,
    weights: Vec<u64>,
    work: u64,
}

struct Target {
    n: usize,
    // Bits of the desired rank minus one, from the least significant bit up.
    prefix: u64,
    complement: bool,
}

impl Target {
    fn threshold_lower_bound(
        &self,
        small_n: usize,
        mut threshold: u64,
        mut gap: u64,
        complement_inner: bool,
    ) -> u64 {
        if complement_inner {
            (threshold, gap) = (gap.saturating_sub(1), threshold + 1);
        }
        for bit in small_n..self.n {
            if self.prefix >> bit & 1 == 0 {
                gap += threshold + 1;
            } else {
                threshold += gap.max(1);
            }
        }
        if self.complement {
            gap.saturating_sub(1)
        } else {
            threshold
        }
    }

    fn consider(
        &self,
        best: &mut Answer,
        dist: &Distribution,
        small_n: usize,
        local_threshold: u64,
        lengths: &[u64],
        complement_inner: bool,
        error: u64,
    ) {
        if error > best.error {
            return;
        }
        let mut total_weight = dist.total_weight();
        let mut threshold = local_threshold;
        for &length in lengths {
            let weight = threshold + 1 - length;
            if weight > LIMIT {
                return;
            }
            total_weight += weight;
        }
        if complement_inner {
            if total_weight <= threshold {
                return;
            }
            threshold = total_weight - threshold - 1;
        }
        let mut prefix_weights = [0; MAX_CARDS];
        for (bit, slot) in prefix_weights
            .iter_mut()
            .enumerate()
            .take(self.n)
            .skip(small_n)
        {
            let weight = if self.prefix >> bit & 1 == 0 {
                // Exclude every subset containing this card.
                threshold + 1
            } else {
                // Accept every old subset and exactly the old rank with this card.
                let weight = total_weight.saturating_sub(threshold).max(1);
                threshold += weight;
                weight
            };
            if weight > LIMIT {
                return;
            }
            *slot = weight;
            total_weight += weight;
        }
        let final_threshold = if self.complement {
            if total_weight <= threshold {
                return;
            }
            total_weight - threshold - 1
        } else {
            threshold
        };
        if final_threshold > LIMIT
            || (error, final_threshold.max(1)) >= (best.error, best.threshold)
        {
            return;
        }
        best.error = error;
        best.threshold = final_threshold.max(1);
        if final_threshold == 0 {
            // A cutoff of zero accepted only the empty subset. Keep that count at k = 1.
            best.weights.fill(2);
        } else {
            best.weights = dist
                .weights()
                .chain(lengths.iter().map(|&length| local_threshold + 1 - length))
                .chain(prefix_weights[small_n..self.n].iter().copied())
                .collect();
        }
    }

    fn fit(
        &self,
        best: &mut Answer,
        dist: &Distribution,
        small_n: usize,
        required: u64,
        complement_inner: bool,
        refinement: bool,
    ) {
        best.work += 3;
        let extra = small_n - dist.size();
        let full_count = dist.total_count();
        if required > (extra as u64 + 1) * full_count {
            return;
        }
        let base_length = dist.floor_length(required);
        const OFFSETS: &[u64] = &[0, 1, 2, 3, 5, 8, 13, 21];
        let mut thresholds = [0; 44];
        let mut used = 0;
        for &offset in OFFSETS {
            if offset >= base_length || (offset > 0 && extra == 0) {
                break;
            }
            thresholds[used] = base_length - offset - 1;
            used += 1;
        }
        if extra >= 2 {
            // Start near the smallest cutoff with enough capacity for balanced corrections.
            let mut low = 0;
            let mut high = base_length - 1;
            while low < high {
                let mid = (low + high) / 2;
                let capacity = dist.count(mid) + extra as u64 * dist.count_length(mid.div_ceil(2));
                if capacity < required {
                    low = mid + 1;
                } else {
                    high = mid;
                }
            }
            let span = base_length - 1 - low;
            let fractions: &[(u64, u64)] = if refinement {
                &[
                    (0, 1),
                    (1, 32),
                    (1, 16),
                    (1, 8),
                    (3, 16),
                    (1, 4),
                    (3, 8),
                    (1, 2),
                    (5, 8),
                    (3, 4),
                    (7, 8),
                    (15, 16),
                ]
            } else {
                &[(0, 1), (1, 16), (1, 8), (1, 4), (1, 2), (3, 4), (7, 8)]
            };
            // Both candidate sweeps are increasing, so comparing against the
            // previous entry is enough; a full scan here costs O(used) per fit
            // call and fit is the hot loop.
            let mut last = u64::MAX;
            for &(numerator, denominator) in fractions {
                let threshold = low + span * numerator / denominator;
                if used < thresholds.len() && threshold != last {
                    thresholds[used] = threshold;
                    used += 1;
                    last = threshold;
                }
            }
            // The score is logarithmic in k, so cutoffs just above the smallest
            // feasible one are worth far more than evenly spaced ones.
            for off in [1_u64, 2, 3, 5, 8, 13, 21, 34, 55, 89, 144, 233] {
                let threshold = low + off;
                if threshold >= base_length {
                    break;
                }
                if used < thresholds.len() && threshold != last {
                    thresholds[used] = threshold;
                    used += 1;
                    last = threshold;
                }
            }
        }
        for &threshold in &thresholds[..used] {
            best.work += 1;
            let full = threshold == dist.total_weight();
            let gap = if extra >= 2 {
                // The weights of any two correction cards sum to at least k + 1.
                dist.total_weight() + extra as u64 - 1
            } else if full {
                0
            } else {
                dist.total_weight() + extra as u64 - threshold
            };
            let lower_bound = self.threshold_lower_bound(small_n, threshold, gap, complement_inner);
            if lower_bound > LIMIT || (best.error == 0 && lower_bound >= best.threshold) {
                continue;
            }
            let missing = required - dist.count(threshold);
            if extra == 0 || missing == 0 {
                let lengths = [0; MAX_CARDS];
                self.consider(
                    best,
                    dist,
                    small_n,
                    threshold,
                    &lengths[..extra],
                    complement_inner,
                    missing,
                );
                if extra == 0 && threshold < dist.total_weight() {
                    self.consider(
                        best,
                        dist,
                        small_n,
                        threshold + 1,
                        &[],
                        complement_inner,
                        dist.count(threshold + 1).abs_diff(required),
                    );
                }
                continue;
            }
            let capacity = dist.count_length(threshold)
                + (extra - 1) as u64 * dist.count_length(threshold.div_ceil(2));
            if !full && missing.saturating_sub(capacity) > best.error {
                continue;
            }
            let greedy_attempts = if extra == 1 { 1 } else { OFFSETS.len() };
            let balanced_attempts = if full || extra < 2 { 0 } else { 4 };
            let tail_offsets: &[u64] = if refinement && extra >= 3 {
                &[1, 2, 3, 5, 8, 13, 21, 34, 55, 89]
            } else {
                &[]
            };
            for (balanced, first_offset, tail_offset) in OFFSETS[..greedy_attempts]
                .iter()
                .map(|&offset| (false, offset, 0))
                .chain(
                    OFFSETS[..balanced_attempts]
                        .iter()
                        .map(|&offset| (true, offset, 0)),
                )
                .chain(tail_offsets.iter().map(|&offset| (false, 0, offset)))
            {
                let mut lengths = [0; MAX_CARDS];
                let mut remain = missing;
                let mut cap = if full {
                    LIMIT + 1
                } else if balanced {
                    threshold.div_ceil(2)
                } else {
                    threshold
                };
                for (index, slot) in lengths[..extra].iter_mut().enumerate() {
                    let floor = dist.floor_length(remain).min(cap);
                    let mut length = if index == 0 {
                        floor.saturating_sub(first_offset)
                    } else if index + 2 == extra {
                        floor.saturating_sub(tail_offset)
                    } else {
                        floor
                    };
                    if index + 1 == extra && length < cap && length < dist.total_weight() + 1 {
                        let down = dist.count_length(length).abs_diff(remain);
                        let up = dist.count_length(length + 1).abs_diff(remain);
                        if up < down {
                            length += 1;
                        }
                    }
                    let added = dist.count_length(length);
                    *slot = length;
                    if index + 1 == extra {
                        remain = remain.abs_diff(added);
                    } else {
                        remain -= added;
                    }
                    if remain == 0 {
                        break;
                    }
                    if !full {
                        // Two correction cards must never fit together.
                        cap = cap.min(threshold + 1 - length);
                    }
                }
                let threshold = if full {
                    // The base count is constant here, so choose k after fitting the corrections.
                    let mut largest = 0;
                    let mut second = 0;
                    for &length in &lengths[..extra] {
                        if length >= largest {
                            second = largest;
                            largest = length;
                        } else {
                            second = second.max(length);
                        }
                    }
                    threshold.max(if second == 0 {
                        largest
                    } else {
                        largest + second - 1
                    })
                } else {
                    threshold
                };
                self.consider(
                    best,
                    dist,
                    small_n,
                    threshold,
                    &lengths[..extra],
                    complement_inner,
                    remain,
                );
            }
        }
    }
}

fn solve(n: usize, required: u64) -> Answer {
    let mut best = Answer {
        error: required.abs_diff(n as u64 + 1),
        threshold: 1,
        weights: vec![1; n],
        work: 0,
    };
    let universe = 1 << n;
    if required <= n as u64 + 1 {
        let mut weights = vec![2; n];
        weights[..required as usize - 1].fill(1);
        return Answer {
            error: 0,
            threshold: 1,
            weights,
            work: 0,
        };
    }
    if required == universe - 1 {
        return Answer {
            error: 0,
            threshold: n as u64 - 1,
            weights: vec![1; n],
            work: 0,
        };
    }
    let mut targets = Vec::new();
    // Complementing each subset maps a cutoff k to total_weight - k - 1.
    for (count, complement) in [(required, false), (universe - required, true)] {
        let target = Target {
            n,
            prefix: count - 1,
            complement,
        };
        for small_n in 1..=n {
            let total = 1 << small_n;
            let suffix = (target.prefix & (total - 1)) + 1;
            targets.push((Target { ..target }, small_n, suffix, false));
            if suffix < total {
                targets.push((Target { ..target }, small_n, total - suffix, true));
            }
        }
    }
    // Cheapest families first so a tight budget still buys the best of them,
    // then the wider tables while time is left.
    let deadline = Deadline {
        start: Instant::now(),
        limit: TIME_LIMIT,
        work_cap: WORK_CAP,
    };
    search(&targets, &mut best, false, false, &deadline);
    search_two_shifts(&targets, &mut best, false, &deadline);
    search(&targets, &mut best, true, false, &deadline);
    search_two_shifts(&targets, &mut best, true, &deadline);
    search_three_shifts(&targets, &mut best, &deadline);
    search(&targets, &mut best, false, true, &deadline);
    search(&targets, &mut best, true, true, &deadline);
    best
}

fn search(
    targets: &[(Target, usize, u64, bool)],
    best: &mut Answer,
    refinement: bool,
    wide: bool,
    deadline: &Deadline,
) {
    let n = targets[0].0.n;
    for m in (0..=n).rev() {
        if deadline.out_of_budget(best.work) {
            return;
        }
        let cases: Vec<_> = targets
            .iter()
            .filter(|(_, small_n, count, _)| {
                *small_n >= m && *count <= (1_u64 << m) * (*small_n - m + 1) as u64
            })
            .collect();
        if cases.is_empty() {
            continue;
        }
        for binary_cards in 0..=m.min(17) {
            if deadline.out_of_budget(best.work) {
                return;
            }
            let groups = m - binary_cards;
            let shapes: &[(usize, usize)] = if refinement {
                &[
                    (1, 4),
                    (3, 2),
                    (5, 2),
                    (6, 2),
                    (3, 3),
                    (5, 3),
                    (6, 3),
                    (2, 4),
                    (3, 4),
                    (5, 4),
                    (7, 4),
                    (1, 5),
                    (5, 5),
                    (7, 5),
                    (3, 6),
                    (6, 6),
                    (3, 7),
                    (7, 7),
                    (2, 9),
                    (5, 9),
                    (9, 9),
                ]
            } else {
                &[
                    (0, 1),
                    (1, 2),
                    (2, 2),
                    (4, 2),
                    (8, 2),
                    (1, 3),
                    (2, 3),
                    (4, 3),
                    (8, 3),
                    (2, 5),
                    (4, 5),
                    (8, 5),
                    (4, 8),
                    (8, 8),
                ]
            };
            for &(heavy, factor) in shapes {
                if deadline.out_of_budget(best.work) {
                    return;
                }
                if heavy >= groups && heavy != 0 {
                    continue;
                }
                if groups != 0 && (factor as u64) << binary_cards > LIMIT {
                    continue;
                }
                let mut weights = vec![1; groups];
                weights[..heavy].fill(factor);
                best.work += 250;
                    let dist = Distribution::new(binary_cards, weights, &[]);
                for &(target, small_n, count, flipped) in &cases {
                    if deadline.out_of_budget(best.work) {
                        return;
                    }
                    target.fit(best, &dist, *small_n, *count, *flipped, refinement);
                }
            }
            if wide && groups >= 4 {
                // Three distinct unit weights widen the reachable coarse shapes.
                const TRIPLES: &[(usize, usize, usize, usize)] = &[
                    (1, 4, 2, 2),
                    (1, 8, 2, 2),
                    (2, 4, 2, 2),
                    (1, 4, 3, 2),
                    (2, 8, 4, 2),
                    (1, 9, 3, 3),
                    (2, 9, 3, 3),
                    (1, 16, 2, 4),
                    (2, 16, 4, 4),
                    (1, 3, 2, 2),
                    (1, 5, 2, 2),
                    (1, 6, 3, 2),
                    (1, 7, 2, 3),
                    (3, 8, 3, 2),
                    (1, 5, 3, 3),
                    (2, 5, 4, 3),
                    (1, 27, 3, 9),
                    (1, 32, 4, 8),
                ];
                for &(h2, f2, h1, f1) in TRIPLES {
                    if deadline.out_of_budget(best.work) {
                        return;
                    }
                    if h2 + h1 >= groups || (f2 as u64) << binary_cards > LIMIT || groups == 0 {
                        continue;
                    }
                    let mut weights = vec![1; groups];
                    weights[..h2].fill(f2);
                    weights[h2..h2 + h1].fill(f1);
                    best.work += 250;
                    let dist = Distribution::new(binary_cards, weights, &[]);
                    for &(target, small_n, count, flipped) in &cases {
                        if deadline.out_of_budget(best.work) {
                            return;
                        }
                        target.fit(best, &dist, *small_n, *count, *flipped, refinement);
                    }
                }
            }
            if binary_cards >= 3 && groups >= 8 {
                let block_size = 1_u64 << binary_cards;
                let mut layouts: Vec<(usize, usize, u64)> = if refinement {
                    vec![
                        (0, 1, block_size + block_size / 4),
                        (0, 1, block_size + block_size / 3),
                        (0, 1, block_size + block_size * 2 / 3),
                        (0, 1, 3 * block_size / 4),
                        (0, 1, 3 * block_size - 1),
                        (2, 2, 2 * block_size - 1),
                        (2, 2, block_size + block_size / 4),
                        (4, 2, 2 * block_size + 1),
                        (6, 2, block_size + block_size / 4),
                        (2, 3, 2 * block_size + block_size / 4),
                        (3, 3, block_size + 1),
                        (4, 3, 2 * block_size - 1),
                        (2, 4, block_size + block_size / 2),
                        (4, 4, block_size + 1),
                        (5, 4, 3 * block_size + 1),
                        (3, 5, 3 * block_size - 1),
                        (0, 1, 4 * block_size - 1),
                        (0, 1, 5 * block_size + 1),
                        (0, 1, 6 * block_size + block_size / 2),
                        (3, 2, 5 * block_size + block_size / 3),
                        (3, 3, 7 * block_size - 1),
                    ]
                } else {
                    vec![
                        (0, 1, block_size + 1),
                        (0, 1, block_size + block_size / 2),
                        (0, 1, 2 * block_size - 1),
                        (0, 1, 2 * block_size + 1),
                        (2, 2, block_size + 1),
                        (4, 2, block_size + block_size / 3),
                        (2, 3, block_size + block_size / 2),
                        (4, 3, 2 * block_size + 1),
                    ]
                };
                if wide {
                    layouts.extend_from_slice(&[
                        (0, 1, block_size / 2 + 1),
                        (0, 1, block_size + block_size / 8),
                        (0, 1, 2 * block_size + block_size / 2),
                        (0, 1, 7 * block_size - 1),
                        (1, 2, block_size + block_size / 2),
                        (2, 2, 3 * block_size + 1),
                        (3, 2, block_size + block_size / 2),
                        (5, 2, 2 * block_size - 1),
                        (1, 3, block_size + block_size / 3),
                        (3, 3, 2 * block_size + block_size / 2),
                        (5, 3, block_size + 1),
                        (1, 4, 2 * block_size - 1),
                        (3, 4, 2 * block_size + block_size / 3),
                        (6, 4, block_size + block_size / 4),
                        (2, 5, block_size + 1),
                        (4, 5, 2 * block_size - 1),
                        (2, 6, 3 * block_size / 2),
                        (4, 8, 2 * block_size + 1),
                    ]);
                }
                for &(heavy, factor, shift) in &layouts {
                    let mut weights = vec![1; groups - 1];
                    weights[..heavy].fill(factor);
                    best.work += 250;
                    let dist = Distribution::new(binary_cards, weights, &[shift]);
                    for &(target, small_n, count, flipped) in &cases {
                        if deadline.out_of_budget(best.work) {
                            return;
                        }
                        target.fit(best, &dist, *small_n, *count, *flipped, refinement);
                    }
                }
            }
        }
    }
}

fn search_three_shifts(
    targets: &[(Target, usize, u64, bool)],
    best: &mut Answer,
    deadline: &Deadline,
) {
    let n = targets[0].0.n;
    for m in (34..=n).rev() {
        if deadline.out_of_budget(best.work) {
            return;
        }
        let cases: Vec<_> = targets
            .iter()
            .filter(|(_, small_n, count, _)| {
                *small_n >= m && *count <= (1_u64 << m) * (*small_n - m + 1) as u64
            })
            .collect();
        if cases.is_empty() {
            continue;
        }
        for binary_cards in 4..=m.min(15) {
            if deadline.out_of_budget(best.work) {
                return;
            }
            let block = 1_u64 << binary_cards;
            for (heavy, factor) in [(0, 1), (2, 2), (4, 3)] {
                if deadline.out_of_budget(best.work) {
                    return;
                }
                if m < binary_cards + 3 + heavy.max(1) {
                    continue;
                }
                let mut units = vec![1; m - binary_cards - 3];
                units[..heavy].fill(factor);
                for shifts in [
                    [block + 1, block + block / 2, 2 * block - 1],
                    [block / 2 + 1, block + 1, 2 * block + 1],
                    [block + block / 3, 2 * block - 1, 3 * block + 1],
                    [block / 2, block + block / 2, 2 * block + block / 2],
                    [block + 1, 2 * block + 1, 4 * block - 1],
                    [3 * block / 4, block + block / 4, 2 * block + block / 2],
                ] {
                    if deadline.out_of_budget(best.work) {
                        return;
                    }
                    best.work += 250;
                    let dist = Distribution::new(binary_cards, units.clone(), &shifts);
                    for &(target, small_n, count, flipped) in &cases {
                        if deadline.out_of_budget(best.work) {
                            return;
                        }
                        target.fit(best, &dist, *small_n, *count, *flipped, false);
                    }
                }
            }
        }
    }
}

fn search_two_shifts(
    targets: &[(Target, usize, u64, bool)],
    best: &mut Answer,
    wide: bool,
    deadline: &Deadline,
) {
    let n = targets[0].0.n;
    let m_low = if wide { 22 } else { 32 };
    for m in (m_low..=n).rev() {
        if deadline.out_of_budget(best.work) {
            return;
        }
        let cases: Vec<_> = targets
            .iter()
            .filter(|(_, small_n, count, _)| {
                *small_n >= m && *count <= (1_u64 << m) * (*small_n - m + 1) as u64
            })
            .collect();
        if cases.is_empty() {
            continue;
        }
        for binary_cards in (if wide { 3 } else { 4 })..=m.min(16) {
            if deadline.out_of_budget(best.work) {
                return;
            }
            let block = 1 << binary_cards;
            let profiles: &[(usize, usize)] = if wide {
                &[(1, 2), (3, 2), (6, 2), (2, 3), (6, 3), (2, 4), (4, 4), (3, 5), (5, 8)]
            } else {
                &[(0, 1), (2, 2), (4, 2), (4, 3)]
            };
            for &(heavy, factor) in profiles {
                if deadline.out_of_budget(best.work) {
                    return;
                }
                if m < binary_cards + 2 + heavy.max(1) {
                    continue;
                }
                let mut units = vec![1; m - binary_cards - 2];
                units[..heavy].fill(factor);
                let pairs: &[[u64; 2]] = if wide {
                    &[
                        [block / 2 + 1, 2 * block - 1],
                        [block + block / 4, 2 * block + block / 2],
                        [3 * block / 4, block + block / 2],
                        [block + 1, 3 * block - 1],
                        [2 * block - 1, 3 * block + 1],
                        [block / 3, block + block / 2],
                        [block + block / 2, 2 * block + block / 2],
                        [block / 4 + 1, block + block / 4],
                        [block + block / 3, 3 * block / 2],
                        [2 * block + block / 3, 4 * block - 1],
                    ]
                } else {
                    &[
                        [block + 1, block + block / 2],
                        [block + 1, 2 * block - 1],
                        [block / 2, 2 * block - 1],
                        [block + block / 3, 2 * block + 1],
                        [2 * block + 1, 3 * block - 1],
                        [block + block / 2, 4 * block - 1],
                        [block / 2 + 1, block + block / 3],
                    ]
                };
                for &shifts in pairs {
                    if deadline.out_of_budget(best.work) {
                        return;
                    }
                    best.work += 250;
                    let dist = Distribution::new(binary_cards, units.clone(), &shifts);
                    for &(target, small_n, count, flipped) in &cases {
                        if deadline.out_of_budget(best.work) {
                            return;
                        }
                        target.fit(best, &dist, *small_n, *count, *flipped, false);
                    }
                }
            }
        }
    }
}

fn main() {
    let mut input = String::new();
    io::stdin().read_to_string(&mut input).unwrap();
    let mut tokens = input.split_whitespace();
    let n = tokens.next().unwrap().parse().unwrap();
    let required = tokens.next().unwrap().parse().unwrap();
    let answer = solve(n, required);
    println!("{}", answer.threshold);
    println!(
        "{}",
        answer
            .weights
            .iter()
            .map(u64::to_string)
            .collect::<Vec<_>>()
            .join(" ")
    );
}
