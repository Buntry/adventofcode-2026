use std::collections::{BTreeMap, HashMap};

pub fn part1(input: &str) -> String {
    let mut total_cost : i64 = 0;
    let mut current : char = 'r';

    let arc_travel_costs = arc_travel_costs();

    for next in input.trim().chars() {
        total_cost += arc_travel_costs[&(current, next)];
        current = next;    
    }

    total_cost.to_string()
}

pub fn part2(input: &str) -> String {
    part1(&optimal_program(input))
}

fn optimal_program(input: &str) -> String {
    let mut counts = BTreeMap::new();
    for color in input.trim().chars() {
        *counts.entry(color).or_insert(0) += 1;
    }
    let costs = arc_travel_costs();
    let colors: Vec<char> = counts.keys().copied().collect();

    let mut memo = HashMap::new();
    let (_, order) = best_order('r', colors, &counts, &costs, &mut memo);

    order
        .iter()
        .map(|color| color.to_string().repeat(counts[color]))
        .collect()
}

fn best_order(
    current: char,
    remaining: Vec<char>,
    counts: &BTreeMap<char, usize>,
    costs: &HashMap<(char, char), i64>,
    memo: &mut HashMap<(char, Vec<char>), (i64, Vec<char>)>,
) -> (i64, Vec<char>) {
    if remaining.is_empty() {
        return (0, Vec::new());
    }
    let key = (current, remaining);
    if let Some(cached) = memo.get(&key) {
        return cached.clone();
    }

    let mut best = (i64::MIN, Vec::new());
    for &next in &key.1 {
        let rest: Vec<char> = key.1.iter().copied().filter(|&c| c != next).collect();
        let (rest_score, rest_order) = best_order(next, rest, counts, costs, memo);
        let enter_color_score = costs[&(current, next)];
        let repeat_color_score = costs[&(next, next)] * (counts[&next] as i64 - 1);
        let score = enter_color_score + repeat_color_score + rest_score;
        if score > best.0 {
            best = (score, [vec![next], rest_order].concat());
        }
    }

    memo.insert(key, best.clone());
    best
}

fn arc_travel_costs() -> HashMap<(char, char), i64> {
    let colors = ['r', 'o', 'y', 'g', 'b', 'v'];
    let cycle_length = colors.len();

    let mut costs = HashMap::new();
    for (from_index, &from) in colors.iter().enumerate() {
        for (to_index, &to) in colors.iter().enumerate() {
            let distance_right = (to_index + cycle_length - from_index - 1) % cycle_length + 1;
            costs.insert((from, to), distance_right as i64);
        }
    }
    costs
}

#[cfg(test)]
mod tests {
    use super::*;

    const PART1_EX1: &str = "\
roygbv
";
    const PART1_EX2: &str = "\
vbgyor
";
    const PART1_EX3: &str = "\
vvvvvv
";
    const PART2_EX1: &str = "\
vrvbvg
";
    const PART2_EX2: &str = "\
groovyyoyo
";
    const PART2_EX3: &str = "\
roygbvroygbvroygbv
";
    const PART2_EX4: &str = "\
rybryb
";

    #[test]
    fn test_part1_ex1() {
        assert_eq!(part1(PART1_EX1), "11");
    }

    #[test]
    fn test_part1_ex2() {
        assert_eq!(part1(PART1_EX2), "30");
    }

    #[test]
    fn test_part1_ex3() {
        assert_eq!(part1(PART1_EX3), "35");
    }

    #[test]
    fn test_part2_ex1() {
        assert_eq!(part2(PART2_EX1), "33");
    }

    #[test]
    fn test_part2_ex2() {
        assert_eq!(part2(PART2_EX2), "55");
    }

    #[test]
    fn test_part2_ex3() {
        assert_eq!(part2(PART2_EX3), "103");
    }

    #[test]
    fn test_part2_ex4() {
        assert_eq!(part2(PART2_EX4), "32");
    }

    #[test]
    fn test_part2_ex4_optimal() {
        assert_eq!(optimal_program(PART2_EX4), "rrbbyy");
    }
}
