use std::collections::HashMap;

use crate::{Solution, SolutionPair};

pub fn solve(input: &str) -> SolutionPair {
    let ids = parse_input(input);

    let sol1 = get_three_most_common_ids(&ids);
    let sol2 = get_least_three_common_ids(&ids);

    (Solution::from(sol1), Solution::from(sol2))
}

pub fn get_three_most_common_ids(ids: &Vec<i32>) -> i32 {
    let mut map: HashMap<i32, u32> = HashMap::new();
    for id in ids {
        if !map.contains_key(&id) {
            map.insert(*id, 0);
        } else {
            let count = map.get_mut(&id).unwrap();
            *count += 1;
        }
    }

    let mut map_sorted: Vec<(i32, u32)> = map.into_iter().collect();

    map_sorted.sort_by(|a, b| a.1.cmp(&b.1));
    map_sorted.reverse();
    map_sorted
        .iter()
        .take(3)
        .map(|x| x.0)
        .inspect(|x| println!("{x}"))
        .fold(1, |acc, x| acc * x as i32)
}

pub fn get_least_three_common_ids(ids: &Vec<i32>) -> i32 {
    let mut map: HashMap<i32, u32> = HashMap::new();
    for id in ids {
        if !map.contains_key(&id) {
            map.insert(*id, 0);
        } else {
            let count = map.get_mut(&id).unwrap();
            *count += 1;
        }
    }

    let mut map_sorted: Vec<(i32, u32)> = map.into_iter().collect();

    map_sorted.sort_by(|a, b| a.1.cmp(&b.1));
    map_sorted
        .iter()
        .take(3)
        .map(|x| x.0)
        .inspect(|x| println!("{x}"))
        .fold(1, |acc, x| acc * x as i32)
}

pub fn parse_input(input: &str) -> Vec<i32> {
    input
        .trim()
        .lines()
        .map(|line| line.parse().unwrap())
        .collect()
}
