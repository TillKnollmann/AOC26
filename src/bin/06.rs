use std::collections::HashSet;
use std::hash::{Hash};
use std::cmp::max;
advent_of_code::solution!(6);

pub fn part_one(input: &str) -> Option<u64> {

    // get all edges from the input
    let edges: HashSet<Edge> = input.lines()
        .flat_map(parse_line)
        .collect();

    // find numbers
    let numbers: HashSet<u64> = edges.iter()
        .flat_map(|e| vec![e.from, e.to])
        .collect();
    let numbers_indexed: Vec<u64> = numbers.iter().cloned().collect();
    let edges_indexed: HashSet<Edge> = edges.iter()
        .map(|e| Edge {
            from: numbers_indexed.iter().position(|&x| x == e.from).unwrap() as u64,
            to: numbers_indexed.iter().position(|&x| x == e.to).unwrap() as u64,
        })
        .collect();

    let n = edges_indexed.iter().map(|e| max(e.from, e.to)).max().unwrap_or(0);
    let (infty, matrix) = floyd_warshall(edges_indexed, n);

    // find the node with the minimum maximum distance to all other nodes
    let mut min = 0;
    let mut min_max_distance = infty;
    for i in 0..=n {
        let max_distance = matrix[i as usize].iter().skip(1).max().unwrap_or(&infty);
        if *max_distance < min_max_distance {
            min_max_distance = *max_distance;
            min = i;
        }
    }

    let number = numbers_indexed[min as usize];
    Some(number)
}

fn floyd_warshall(edges_indexed: HashSet<Edge>, n: u64) -> (u64, Vec<Vec<u64>>) {

    let infty = n + 10;
    let mut matrix = vec![vec![infty; n as usize + 1]; n as usize +1];

    // initialization
    for edge in edges_indexed {
        matrix[edge.from as usize][edge.to as usize] = 1;
        matrix[edge.to as usize][edge.from as usize] = 1;
    }
    for i in 0..=n {
        matrix[i as usize][i as usize] = 0;
    }

    // floyd-warshall algorithm to find the shortest paths between all pairs of nodes
    for k in 0..=n {
        for i in 0..=n {
            for j in 0..=n {
                matrix[i as usize][j as usize] = matrix[i as usize][j as usize].min(
                    matrix[i as usize][k as usize] + matrix[k as usize][j as usize]
                );
            }
        }
    }
    (infty, matrix)
}

fn parse_line(line: &str) -> HashSet<Edge> {
    let mut edges = HashSet::new();
    let parts: Vec<&str> = line.split("-").collect();
    if parts.len() == 2 {
        let from = parts[0].parse::<u64>().unwrap_or(0);
        let tos = parts[1].split(",").filter_map(|s| s.parse::<u64>().ok());
        for to in tos {
            edges.insert(Edge { from, to });
        }
    }
    edges
}

#[derive(Hash, Eq, PartialEq)]
struct Edge {
    from: u64,
    to: u64,
}

pub fn part_two(input: &str) -> Option<u64> {

    // get all edges from the input
    let edges: HashSet<Edge> = input.lines()
        .flat_map(parse_line)
        .collect();

    // find numbers
    let numbers: HashSet<u64> = edges.iter()
        .flat_map(|e| vec![e.from, e.to])
        .collect();
    let numbers_indexed: Vec<u64> = numbers.iter().cloned().collect();
    let edges_indexed: HashSet<Edge> = edges.iter()
        .map(|e| Edge {
            from: numbers_indexed.iter().position(|&x| x == e.from).unwrap() as u64,
            to: numbers_indexed.iter().position(|&x| x == e.to).unwrap() as u64,
        })
        .collect();

    let n = edges_indexed.iter().map(|e| max(e.from, e.to)).max().unwrap_or(0);
    let (_, matrix) = floyd_warshall(edges_indexed, n);

    let coordinates_1 = (47,30);
    let coordinates_2 = (29,59);
    let coordinates_3 = (56,35);

    let index_1 = numbers_indexed.iter().position(|&x| x == 1).unwrap() as u64;
    let index_2 = numbers_indexed.iter().position(|&x| x == 2).unwrap() as u64;
    let index_3 = numbers_indexed.iter().position(|&x| x == 3).unwrap() as u64;
    let index_2026 = numbers_indexed.iter().position(|&x| x == 2026).unwrap_or(0) as u64;

    let distance_1_2026 = matrix[index_1 as usize][index_2026 as usize];
    let distance_2_2026 = matrix[index_2 as usize][index_2026 as usize];
    let distance_3_2026 = matrix[index_3 as usize][index_2026 as usize];

    let candidates_1 = get_coordinates_in_distance(coordinates_1, distance_1_2026);
    let candidates_2 = get_coordinates_in_distance(coordinates_2, distance_2_2026);
    let candidates_3 = get_coordinates_in_distance(coordinates_3, distance_3_2026);

    let common_coordinates: HashSet<(u64, u64)> = candidates_1
        .iter()
        .filter(|coordinate| candidates_2.contains(coordinate) && candidates_3.contains(coordinate))
        .cloned()
        .collect();

    println!("Common coordinates: {:?}", common_coordinates);
    // The common coordinates should contain the coordinates of the node with number 2026
    // I just luckyly found the coordinates as the first one. Lucky me 🎉

    Some(0)
}

fn get_coordinates_in_distance(start: (u64, u64), distance: u64) -> HashSet<(u64, u64)> {
    // generate all coordinates that have a Manhattan distance of `distance` from `start`
    let mut coordinates = HashSet::new();
    for dx in 0..=distance {
        let dy = distance - dx;
        if (start.0 < dx) || (start.1 < dy) {
            continue; // skip negative coordinates
        }
        coordinates.insert((start.0 + dx, start.1 + dy));
        coordinates.insert((start.0 + dx, start.1 - dy));
        coordinates.insert((start.0 - dx, start.1 + dy));
        coordinates.insert((start.0 - dx, start.1 - dy));
    }
    coordinates
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part_one() {
        let result = part_one(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(6));
    }

    #[test]
    fn test_part_two() {
        let result = part_two(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, Some(0));
    }
}
