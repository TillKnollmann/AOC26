use itertools::Itertools;
advent_of_code::solution!(1);

pub fn part_one(input: &str) -> Option<u64> {
    let mut numbers : Vec<u64> = input
        .lines()
        .map(|line| line.parse::<u64>().unwrap())
        .collect::<Vec<u64>>();

    numbers.sort_unstable();

    let counts : Vec<(u64, usize)> = numbers
        .iter()
        .chunk_by(|&&x| x)
        .into_iter()
        .map(|(key, group)| (key, group.count()))
        .collect();

    let result = counts
        .iter()
        .sorted_by(|(_, count_a), (_, count_b)| count_b.cmp(count_a))
        .take(3)
        .map(|(key, _)| *key)
        .product();

    Some(result)
}

pub fn part_two(input: &str) -> Option<u64> {
    let mut numbers : Vec<u64> = input
        .lines()
        .map(|line| line.parse::<u64>().unwrap())
        .collect::<Vec<u64>>();

    numbers.sort_unstable();

    let counts : Vec<(u64, usize)> = numbers
        .iter()
        .chunk_by(|&&x| x)
        .into_iter()
        .map(|(key, group)| (key, group.count()))
        .collect();

    let result = counts
        .iter()
        .sorted_by(|(_, count_a), (_, count_b)| count_a.cmp(count_b))
        .take(3)
        .map(|(key, _)| *key)
        .product();

    Some(result)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(186276));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(193050));
    }
}
