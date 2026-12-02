use std::env;
use std::fs::File;
use std::collections::HashMap;
use std::io::{prelude::*};

fn parse_input(file_path: &str) -> Vec<u8> {
    let mut file = File::open(file_path).unwrap();
    let mut buf = Vec::new();
    file.read_to_end(&mut buf).unwrap();
    buf
}

fn get_waypoint(idx: usize) -> u8 {
    *b"roygbv".get(idx % 6).unwrap()
}

fn solution_star_one(program: &[u8]) -> u64 {
    let mut steps = 1;
    program.iter().for_each(|instruction| {
        while get_waypoint(steps) != *instruction {
            steps += 1;
        }
        steps += 1;
    });
    (steps - 1) as u64
}

fn solution_star_two(program: &mut [u8]) -> u64 {
    let cmp_vals = HashMap::from([
        (b'r', 0),
        (b'v', 1),
        (b'b', 2),
        (b'g', 3),
        (b'y', 4),
        (b'o', 5),
    ]);
    program.sort_by_key(|val| *cmp_vals.get(val).unwrap());

    solution_star_one(program)
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let mut lines = parse_input(args.get(1).unwrap());

    // Star one
    let star_one = solution_star_one(&lines);
    println!("Solution Star One: {:#?}", star_one);

    // Star two
    let star_two = solution_star_two(&mut lines);
    println!("Solution Star Two: {:#?}", star_two);
}
