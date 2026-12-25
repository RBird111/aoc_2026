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
    fn solve_part_1(input: &str) -> u32 {
        let data = Self::process_input(input);
        let mut sum = 0;
        for row in data {
            'outer: for size in 1..row.len() {
                let mut base = vec![b'?'; size];
                for chunk in row.chunks(size) {
                    for (i, &c) in chunk.iter().enumerate() {
                        match (c, base[i]) {
                            (a, b) if a == b => (),
                            (b'?', _b) => (),
                            (a, b'?') => base[i] = a,
                            _ => continue 'outer,
                        }
                    }
                }
                sum += size;
                break 'outer;
            }
        }
        sum as _
    }

    fn solve_part_2(input: &str) -> u32 {
        0
    }

    fn process_input(input: &str) -> Vec<Vec<u8>> {
        input.lines().map(|l| l.as_bytes().to_vec()).collect()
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
}
