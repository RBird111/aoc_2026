use std::cmp::Reverse;
use std::collections::HashMap;

pub struct Day1;

impl crate::Day for Day1 {
    fn day_u32(&self) -> u32 {
        1
    }

    fn part_1(&self) -> String {
        let input = include_str!("../data/day_01/day_01.txt");
        Self::solve_part_1(input).to_string()
    }

    fn part_2(&self) -> String {
        let input = include_str!("../data/day_01/day_01.txt");
        Self::solve_part_2(input).to_string()
    }
}

impl Day1 {
    fn solve_part_1(input: &str) -> u32 {
        let mut freq_map = HashMap::new();
        Self::process_input(input)
            .into_iter()
            .for_each(|id| *freq_map.entry(id).or_insert(0) += 1);
        let mut freq_vec = Vec::from_iter(freq_map);
        freq_vec.sort_unstable_by_key(|&(_, freq)| Reverse(freq));
        freq_vec.iter().take(3).map(|(id, _)| id).product()
    }

    fn solve_part_2(input: &str) -> u32 {
        let mut freq_map = HashMap::new();
        Self::process_input(input)
            .into_iter()
            .for_each(|id| *freq_map.entry(id).or_insert(0) += 1);
        let mut freq_vec = Vec::from_iter(freq_map);
        freq_vec.sort_unstable_by_key(|&(_, freq)| freq);
        freq_vec.iter().take(3).map(|(id, _)| id).product()
    }

    fn process_input(input: &str) -> Vec<u32> {
        input
            .lines()
            .filter_map(|l| l.parse::<u32>().ok())
            .collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1_1() {
        let input = include_str!("../data/day_01/day_01_test.txt");
        let expected = 186276;
        let actual = Day1::solve_part_1(input);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_2_1() {
        let input = include_str!("../data/day_01/day_01_test.txt");
        let expected = 193_050;
        let actual = Day1::solve_part_2(input);
        assert_eq!(expected, actual);
    }
}
