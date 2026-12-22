pub struct Day2;

impl crate::Day for Day2 {
    fn day_u32(&self) -> u32 {
        2
    }

    fn part_1(&self) -> String {
        let input = include_str!("../data/day_02/day_02.txt");
        Self::solve_part_1(input).to_string()
    }

    fn part_2(&self) -> String {
        let input = include_str!("../data/day_02/day_02.txt");
        Self::solve_part_2(input).to_string()
    }
}

impl Day2 {
    fn solve_part_1(input: &str) -> u32 {
        Self::calc_pat_dist(Self::process_input(input))
    }

    fn solve_part_2(input: &str) -> u32 {
        let mut data = Self::process_input(input);
        data.sort_unstable_by(|&a, &b| {
            let a_dist = Self::calc_pat_dist(vec![b'r', a]);
            let b_dist = Self::calc_pat_dist(vec![b'r', b]);
            b_dist.cmp(&a_dist)
        });
        Self::calc_pat_dist(data)
    }

    fn calc_pat_dist(pat: Vec<u8>) -> u32 {
        let (mut idx, pattern) = (0, b"roygbv");
        for b in pat {
            idx += 1;
            while pattern[idx % pattern.len()] != b {
                idx += 1;
            }
        }
        idx as _
    }

    fn process_input(input: &str) -> Vec<u8> {
        input.lines().flat_map(|l| l.bytes()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1_1() {
        let input = include_str!("../data/day_02/day_02_test_01.txt");
        let expected = 16;
        let actual = Day2::solve_part_1(input);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_1_2() {
        let input = include_str!("../data/day_02/day_02_test_02.txt");
        let expected = 11;
        let actual = Day2::solve_part_1(input);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_2_1() {
        let input = include_str!("../data/day_02/day_02_test_03.txt");
        let expected = 32;
        let actual = Day2::solve_part_2(input);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_2_2() {
        let input = include_str!("../data/day_02/day_02_test_04.txt");
        let expected = 33;
        let actual = Day2::solve_part_2(input);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_2_3() {
        let input = include_str!("../data/day_02/day_02_test_05.txt");
        let expected = 55;
        let actual = Day2::solve_part_2(input);
        assert_eq!(expected, actual);
    }
}
