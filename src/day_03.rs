pub struct Day3;

impl crate::Day for Day3 {
    fn day_u32(&self) -> u32 {
        3
    }

    fn part_1(&self) -> String {
        let input = include_str!("../data/day_03.txt");
        Self::solve_part_1(input).to_string()
    }

    fn part_2(&self) -> String {
        let input = include_str!("../data/day_03.txt");
        Self::solve_part_2(input).to_string()
    }
}

impl Day3 {
    fn solve_part_1(input: &str) -> u32 {
        0
    }

    fn solve_part_2(input: &str) -> u32 {
        0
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
    fn test_part_1() {
        let input = include_str!("../data/day_03_test_01.txt");
        let expected = 186276;
        let actual = Day3::solve_part_1(input);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_2() {
        let input = include_str!("../data/day_03_test_01.txt");
        let expected = 193_050;
        let actual = Day3::solve_part_2(input);
        assert_eq!(expected, actual);
    }
}
