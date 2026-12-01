use std::collections::HashMap;

pub fn part1(input: &str) -> String {
    let pairs: Vec<(i64, u64)> = sorted_counts(input);
    let top3: Vec<(i64, u64)> = pairs.into_iter().take(3).collect();
    top3.iter().map(|(key, _)| key).product::<i64>().to_string()
}

pub fn part2(input: &str) -> String {
    let pairs: Vec<(i64, u64)> = sorted_counts(input);
    let bot3: Vec<(i64, u64)> = pairs.into_iter().rev().take(3).collect();
    bot3.iter().map(|(key, _)| key).product::<i64>().to_string()
}

fn sorted_counts(input: &str) -> Vec<(i64, u64)> {
    let mut counts = HashMap::new();
    for line in input.lines() {
        *counts.entry(line.parse().unwrap()).or_insert(0) += 1;
    }
    let mut pairs: Vec<_> = counts.into_iter().collect();
    pairs.sort_by(|(_, a), (_, b)| b.cmp(a)); // highest first
    pairs
}

#[cfg(test)]
mod tests {
    use super::*;

    const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

    #[test]
    fn test_part1() {
        assert_eq!(part1(EXAMPLE), "186276");
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2(EXAMPLE), "193050");
    }
}
