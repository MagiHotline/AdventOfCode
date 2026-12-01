use std::{fs::*, io::Read};

// Enumerations of direction
#[derive(Debug, PartialEq)]
enum Direction {
    Left,
    Right
}

// Parsing the input from file
#[derive(Debug, PartialEq)]
struct Instruction {
    direction: Direction,
    number: i32
}

impl TryFrom<&str> for Direction {
    type Error = String;
    fn try_from(dial: &str) -> Result<Self, Self::Error> {
        match dial {
            "L" => Ok(Direction::Left),
            "R" => Ok(Direction::Right),
            _ => Err(String::from("Direction was not chosen"))
        }
    }
}

impl From<&str> for Instruction {

    fn from(dial: &str) -> Self {
        let direction = Direction::try_from(&dial.trim()[0..1])
            .unwrap_or_else(|x| panic!("{}", &x));
        //println!("{}", dial[1..].to_owned()); // same as using String::form(dial[1..])
        let number = dial.trim()[1..].parse().expect("String cannot be parsed");

        Instruction::new(direction, number)
    }

}

impl Instruction {
    fn new(direction : Direction, number : i32) -> Instruction {
        Instruction { direction , number }
    }
}

fn parse_input(content_file : &str) -> Vec<Instruction> {
    content_file
        .trim()
        .lines()
        .map(|x| Instruction::from(x))
        .collect()
}

fn main() {

    let mut file = File::open("input.txt").expect("Opening the file failed");

    let mut buf = String::new();
    file.read_to_string(&mut buf).expect("Failed to read the file");

    let instructions = parse_input(&buf);

    let mut dial : i32 = 50;
    let mut solution_1 : i32 = 0;
    let mut unwrapped_dial = 0;

    for ins in instructions {

        println!("Counter: {}, {:?}, dial: {}", solution_1, ins, dial);

        unwrapped_dial = dial; // Unwrapped = 80 che Dial = 80

        match ins.direction {
            Direction::Left => {
                dial = (dial - ins.number).rem_euclid(100);

                println!("{}, {}", unwrapped_dial, ins.number);
                if (ins.number - unwrapped_dial) > 100 {
                    solution_1 += (ins.number + unwrapped_dial) / 100;
                }

            },
            Direction::Right => {
                dial = (dial + ins.number).rem_euclid(100);

                println!("{}, {}", unwrapped_dial, ins.number);

                if (ins.number + unwrapped_dial) > 100 {
                    solution_1 += (ins.number + unwrapped_dial) / 100;
                }
            }
        }

        // If I land on zero then sum one
        if dial == 0 { solution_1 = solution_1 + 1; }

    }

    println!("SOLUZIONE: {}", solution_1);

}

#[cfg(test)]
mod test {

    use super::*; // to use every function in this file

    #[test]
    fn test_from_istruction() {
        let s = "L31";
        let ins = Instruction::from(s);
        assert_eq!(ins, Instruction::new(Direction::Left, 31));
    }

    #[test]
    #[should_panic]
    fn test_inst_should_panic() {
        let s = "";
        let _ = Instruction::from(s);
    }

}
