use crate::{Solution, SolutionPair};

#[derive(Debug, Clone, Copy, PartialEq, PartialOrd, Eq, Ord)]
pub enum Waypoints {
    Red = 1,
    Orange = 2,
    Yellow = 3,
    Green = 4,
    Blue = 5,
    Violet = 6,
}

impl From<char> for Waypoints {
    fn from(c: char) -> Self {
        match c {
            'r' => Waypoints::Red,
            'o' => Waypoints::Orange,
            'y' => Waypoints::Yellow,
            'g' => Waypoints::Green,
            'b' => Waypoints::Blue,
            'v' => Waypoints::Violet,
            _ => panic!("Failed conversion"),
        }
    }
}

pub fn solve(input: &str) -> SolutionPair {
    let mut ways = parse_input(input);

    let sol1 = calculate_distance(&ways);
    let new_program = rearrange(&mut ways);
    let sol2 = calculate_distance(&new_program);

    (Solution::from(sol1), Solution::from(sol2))
}

pub fn calculate_distance(program: &Vec<Waypoints>) -> i32 {
    let mut result = 0;
    let mut current = Waypoints::Red;

    for i in 0..program.len() {
        if let Some(to_go) = program.get(i) {
            let mut distance: i32 = (*to_go as i32 - current as i32).rem_euclid(6);
            if distance == 0 {
                distance = 6;
            }
            result += distance;
            current = *to_go;
        }
    }

    result
}

pub fn rearrange(program: &mut Vec<Waypoints>) -> Vec<Waypoints> {
    let mut program_rearranged: Vec<Waypoints> = vec![];
    let mut to_search = Waypoints::Red;
    // The idea is this: start from red and take always red until they are finished
    // and so on with the next waypoint which for the better needs to be the previous one6259
    while !program.is_empty() {
        let mut i = 0;
        while i < program.len() {
            if let Some(to_go) = program.get(i) {
                if *to_go == to_search {
                    program_rearranged.push(*to_go);
                    program.remove(i);
                } else {
                    i += 1;
                }
            }
        }

        // Get the previous one
        to_search = match to_search {
            Waypoints::Red => Waypoints::Violet,
            Waypoints::Orange => Waypoints::Red,
            Waypoints::Yellow => Waypoints::Orange,
            Waypoints::Green => Waypoints::Yellow,
            Waypoints::Blue => Waypoints::Green,
            Waypoints::Violet => Waypoints::Blue,
        };
    }
    program_rearranged
}

pub fn parse_input(input: &str) -> Vec<Waypoints> {
    input
        .trim()
        .chars()
        .map(|char| Waypoints::from(char))
        .collect()
}
