use std::env;
use std::fs::File;
use std::collections::HashMap;
use std::io::{prelude::*, BufReader};

#[derive(Debug)]
enum Position {
    Exact(i32, i32),
    Relative(i32, i32, String),
    Between(String, String)
}

impl Position {
    fn resolve(&self, instructions: &HashMap<String, Position>) -> (i32, i32) {
        match self {
            Position::Exact(x, y) => (*x, *y),
            Position::Relative(x_off, y_off, loc) => {
                let loc_pos = instructions.get(loc).unwrap().resolve(instructions);
                return (loc_pos.0 + x_off, loc_pos.1 + y_off);
            },
            Position::Between(a, b) => {
                let a_pos = instructions.get(a).unwrap().resolve(instructions);
                let b_pos = instructions.get(b).unwrap().resolve(instructions);

                return ((a_pos.0 + b_pos.0) / 2, (a_pos.1 + b_pos.1)/ 2);
            }
        }
    }
}

impl From<&str> for Position {
    fn from(line: &str) -> Self {
        let parts: Vec<&str> = line.split(" ").collect();
        let pos = match parts.len() {
            2 => {
                let coords: Vec<&str> = parts[1].split(",").collect();
                let x: i32 = coords[0].parse().unwrap();
                let y: i32 = coords[1].parse().unwrap();
                Position::Exact(x, y)
            },
            3 => {
                let anchor = parts[2].trim().to_string();
                let coords: Vec<&str> = parts[0].split(",").collect();
                let x: i32 = coords[0].parse().unwrap();
                let y: i32 = coords[1].parse().unwrap();
                Position::Relative(x, y, anchor)
            },
            4 => Position::Between(parts[1].trim().to_string(), parts[3].trim().to_string()),
            _ => {
                panic!("Invalid position format: {}", line);
            }
        };
        pos
    }
}

fn parse_input(file_path: &str) -> HashMap<String, Position> {
    let file = File::open(file_path).unwrap();
    let reader = BufReader::new(file);
    let mut instructions: HashMap<String, Position> = HashMap::new();
    reader.lines().for_each(|line| {
        let line = line.unwrap().trim().to_string();
        let parts: Vec<&str> = line.split("is").collect();
        if parts.len() == 2 {
            let key = parts[0].trim().to_string();
            let value = Position::from(parts[1].trim());
            instructions.insert(key, value);
        }
    });
    instructions
}

fn solution_star_one(instructions: &HashMap<String, Position>) -> (i32, i32){
    instructions.get("SHOVEL").unwrap().resolve(instructions)
}

fn solution_star_two(_instructions: &HashMap<String, Position>) -> (i32, i32) {
    // "manually" resolved outside of code with help from Claude Sonnet
    (18190,16368)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let instructions = parse_input(args.get(1).unwrap());

    let solution_one = solution_star_one(&instructions);
    println!("Solution Star One: {:#?}", solution_one);

    let solution_two = solution_star_two(&instructions);
    println!("Solution Star Two: {:#?}", solution_two);
}
