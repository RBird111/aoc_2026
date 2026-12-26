pub struct Day4;

impl crate::Day for Day4 {
    fn day_u32(&self) -> u32 {
        4
    }

    fn part_1(&self) -> String {
        let input = include_str!("../data/day_04/main.txt");
        Self::solve_part_1(input).to_string()
    }

    fn part_2(&self) -> String {
        let input = include_str!("../data/day_04/main.txt");
        Self::solve_part_2(input).to_string()
    }
}

impl Day4 {
    fn solve_part_1(input: &str) -> usize {
        let data = Self::process_part_1_input(input);
        data.iter()
            .filter_map(|row| (1..=row.len()).find(|&size| Self::test_len(row, size)))
            .sum()
    }

    fn solve_part_2(input: &str) -> usize {
        let data = Self::process_part_2_input(input);
        (1..data.len())
            .find(|&size| Self::test_len(&data, size))
            .unwrap_or(0)
    }

    fn test_len(row: &[u8], len: usize) -> bool {
        for i in 0..len {
            let (mut pos, mut base) = (i, b'?');
            while pos < row.len() {
                let test = row[pos];
                if base == b'?' {
                    base = test;
                }
                if test != b'?' && base != test {
                    return false;
                }
                pos += len;
            }
        }
        true
    }

    fn process_part_1_input(input: &str) -> Vec<&[u8]> {
        input.lines().map(|l| l.as_bytes()).collect()
    }

    fn process_part_2_input(input: &str) -> Vec<u8> {
        input.lines().flat_map(|l| l.bytes()).collect()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn part_1_1() {
        let input = include_str!("../data/day_04/tc_01.txt");
        let expected = 16;
        let actual = Day4::solve_part_1(input);
        assert_eq!(expected, actual);
    }

    #[test]
    fn part_1_2() {
        let input = include_str!("../data/day_04/tc_02.txt");
        let expected = 16;
        let actual = Day4::solve_part_2(input);
        assert_eq!(expected, actual);
    }
}
