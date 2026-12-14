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
        let data = Self::process_input(input);
        let (rows, cols) = (data.len(), data.first().unwrap_or(&vec![]).len());
        (0..rows)
            .flat_map(|r| (0..cols).map(move |c| (r, c)))
            .filter(|&(r, c)| data[r][c] == b'#')
            .map(|(r, c)| {
                (1..(rows - r).min(cols - c))
                    .filter(|&n| {
                        [data[r + n][c], data[r][c + n], data[r + n][c + n]]
                            .iter()
                            .all(|&b| b == b'#')
                    })
                    .count() as u32
            })
            .sum()
    }

    fn solve_part_2(input: &str) -> u32 {
        0
    }

    fn process_input(input: &str) -> Vec<Vec<u8>> {
        input.lines().map(|l| l.as_bytes().to_owned()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_1_1() {
        let input = include_str!("../data/day_03_test_01.txt");
        let expected = 5;
        let actual = Day3::solve_part_1(input);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_1_2() {
        let input = include_str!("../data/day_03_test_02.txt");
        let expected = 30;
        let actual = Day3::solve_part_1(input);
        assert_eq!(expected, actual);
    }

    #[test]
    fn test_part_1_3() {
        let input = include_str!("../data/day_03_test_03.txt");
        let expected = 2;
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
