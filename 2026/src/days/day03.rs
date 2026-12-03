use crate::{Solution, SolutionPair};

pub fn solve(input: &str) -> SolutionPair {
    let ground = parse_input(input);

    let sol1 = calculate_squares(&ground);
    let sol2 = calculate_squares_rot(&ground);

    (Solution::from(sol1), Solution::from(sol2))
}

pub fn calculate_squares(ground: &Vec<Vec<char>>) -> u32 {
    let mut n_squares = 0;

    for (x, row) in ground.iter().enumerate() {
        for (y, current) in row.iter().enumerate() {
            if *current == '#' {
                for k in (y + 1)..row.len() {
                    if *row.get(k).expect("Failed to get the east tree") == '#' {
                        let side_len = k - y;
                        if x + side_len >= ground.len() {
                            continue;
                        }

                        let south_right = *ground
                            .get(x + side_len)
                            .expect("Failed to get south tree")
                            .get(y)
                            .expect("Failed to get south right tree")
                            == '#';
                        let south_left = *ground
                            .get(x + side_len)
                            .expect("Failed to get south tree")
                            .get(k)
                            .expect("Failed to get south right tree")
                            == '#';
                        if south_left && south_right {
                            n_squares += 1;
                        }
                    }
                }
            }
        }
    }

    n_squares
}

pub fn calculate_squares_rot(ground: &Vec<Vec<char>>) -> u32 {
    let mut n_squares = 0;

    for (x, row) in ground.iter().enumerate() {
        for (y, current) in row.iter().enumerate() {
            // first tree (x,y)
            if *current == '#' {
                // search for the second tree
                // second tree (r,k)
                for r in x..ground.len() {
                    for k in if r == x {
                        (y + 1)..row.len() // If you are in the same spot of where you found check only after it
                    } else {
                        0..row.len() // If you are searching in all the other lines check all the line
                    } {
                        if *ground
                            .get(r)
                            .expect("Failed to get the second tree")
                            .get(k)
                            .expect("Failed to get the second tree")
                            == '#'
                        {
                            // take horizontal and vertical distance (manhattan distance to the tree)
                            let (diffx, diffy) = (r as isize - x as isize, k as isize - y as isize);
                            // check out of bounds
                            let (south_right_x, south_right_y) =
                                (r as isize + diffy, k as isize - diffx);
                            let (south_left_x, south_left_y) =
                                (x as isize + diffy, y as isize - diffx);

                            let max_rows = ground.len() as isize;
                            let max_cols = row.len() as isize;

                            if south_right_x < 0
                                || south_right_x >= max_rows
                                || south_left_x < 0
                                || south_left_x >= max_rows
                                || south_right_y < 0
                                || south_right_y >= max_cols
                                || south_left_y < 0
                                || south_left_y >= max_cols
                                // You need diffy to be always positive so that you don't count trees twice
                                // I only count the "right" tree corner
                                || diffy <= 0
                            {
                                continue;
                            }

                            let south_right = *ground
                                .get(south_right_x as usize)
                                .expect("Failed to get south tree")
                                .get(south_right_y as usize)
                                .expect("Failed to get south right tree")
                                == '#';
                            let (south_left_x, south_left_y) =
                                (x as isize + diffy, y as isize - diffx);
                            let south_left = *ground
                                .get(south_left_x as usize)
                                .expect("Failed to get south tree")
                                .get(south_left_y as usize)
                                .expect("Failed to get south right tree")
                                == '#';

                            if south_left && south_right {
                                n_squares += 1;
                            }
                        }
                    }
                }
            }
        }
    }

    n_squares
}

pub fn parse_input(input: &str) -> Vec<Vec<char>> {
    input
        .trim()
        .lines()
        .map(|line| line.trim().chars().collect())
        .collect()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_base() {
        let input = "
            #...#
            .....
            .....
            .....
            #...#
        ";

        let ground = parse_input(input);
        assert_eq!(calculate_squares(&ground), 1);
    }

    #[test]
    fn test_base_2() {
        let input = "
            #..#
            .##.
            .##.
            #..#
        ";

        let ground = parse_input(input);
        assert_eq!(calculate_squares(&ground), 2);
    }

    #[test]
    fn test_1() {
        let input = "
            #.#.#
            .....
            #.#.#
            .....
            #.#.#
        ";

        let ground = parse_input(input);
        assert_eq!(calculate_squares(&ground), 5);
    }

    #[test]
    fn test_2() {
        let input = "
            #####
            #####
            #####
            #####
            #####
        ";

        let ground = parse_input(input);
        assert_eq!(calculate_squares(&ground), 30);
    }

    #[test]
    fn test_rot_1() {
        let input = "
            .#...
            ....#
            .....
            #....
            ...#.
        ";

        let ground: Vec<Vec<char>> = parse_input(input);
        assert_eq!(calculate_squares_rot(&ground), 1);
    }

    #[test]
    fn test_rot_2() {
        let input = "
            #######
            #######
            #######
            #######
            #######
            #######
            #######
        ";

        let ground = parse_input(input);
        assert_eq!(calculate_squares_rot(&ground), 196);
    }

    #[test]
    fn test_rot_3() {
        let input = "
            ....#..
            .......
            #......
            .......
            ......#
            .......
            ..#....
        ";

        let ground = parse_input(input);
        assert_eq!(calculate_squares_rot(&ground), 1);
    }
}
