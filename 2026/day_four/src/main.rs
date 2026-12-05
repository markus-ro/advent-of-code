use std::env;
use std::fs::File;
use std::io::{prelude::*, BufReader};

fn parse_input(file_path: &str) -> Vec<Vec<u8>>{
    let file = File::open(file_path).unwrap();
    let reader = BufReader::new(file);
    reader.lines().map(|line| line.unwrap().bytes().collect()).collect()
}

fn solve_line(line: &[u8]) -> usize {
    for pat_len in 1..=line.len() {
        let mut pattern: Vec<Option<u8>> = vec![None; pat_len];
        let mut valid = true;

        for (index, &given) in line.iter().enumerate() {
            if given == b'?' {
                continue;
            }

            let position = index % pat_len;
            match pattern[position] {
                None => pattern[position] = Some(given),
                Some(color) if color != given => {
                    valid = false;
                    break;
                }
                _ => {}
            }
        }

        if valid {
            return pat_len;
        }
    }

    line.len()
}

fn solution_star_one(lines: &[Vec<u8>]) -> usize {
    lines.iter().map(|l| solve_line(l)).sum()
}

fn solution_star_two(lines: &[Vec<u8>]) -> usize{
    solve_line(&lines.concat())
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let lines = parse_input(args.get(1).unwrap());

    // Star one
    let star_one = solution_star_one(&lines);
    println!("Solution Star One: {}", star_one);

    // Star two
    let star_two = solution_star_two(&lines);
    println!("Solution Star Two: {}", star_two)
}
