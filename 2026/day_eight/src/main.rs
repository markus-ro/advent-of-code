use std::env;
use std::fs::File;
use std::io::{prelude::*, BufReader};

#[derive(Debug)]
struct Parameters {
    seed: String,
    start: u128,
    length: u128,
}

fn parse_input(file_path: &str) -> Parameters {
    let file = File::open(file_path).unwrap();
    let reader = BufReader::new(file);
    let mut line_iter = reader.lines().into_iter();

    let seed = line_iter.next().unwrap().unwrap().trim().to_string();
    let start = line_iter.next().unwrap().unwrap().trim().parse::<u128>().unwrap();
    let length = line_iter.next().unwrap().unwrap().trim().parse::<u128>().unwrap();

    Parameters { seed, start, length }
}

fn solution_star_one(params: &Parameters) -> String{
    let mut password: Vec<u8> = params.seed.bytes().collect();

    let mut idx: usize = 0;
    while password.len() < (params.start + params.length) as usize {
        let mut extension = password.get(idx..=idx + idx).unwrap().to_vec();
        extension.reverse();
        password.extend(extension);
        idx += 1;
    }

    let start = (params.start - 1) as usize;
    let end = (params.start  + params.length - 1) as usize;
    String::from_utf8(password[start..end].to_vec()).unwrap()
}

fn byte_at_position(seed: &[u8], mut position: u128) -> u8 {
    let seed_len = seed.len() as u128;

    while position >= seed_len {
        let mut low = 0u128;
        let mut high = 1u128;
        while seed_len + (high + 1) * (high + 2) / 2 <= position {
            high *= 2;
        }

        while low < high {
            let middle = low + (high - low) / 2;
            let chunk_end = seed_len + (middle + 1) * (middle + 2) / 2;
            if position < chunk_end {
                high = middle;
            } else {
                low = middle + 1;
            }
        }

        let chunk_start = seed_len + low * (low + 1) / 2;
        position = 2 * low - (position - chunk_start);
    }

    seed[position as usize]
}

fn solution_star_two(params: &Parameters) -> String {
    let target_start = params.start + 100000000000000 - 1;
    let seed = params.seed.as_bytes();

    let result: Vec<u8> = (0..params.length)
        .map(|offset| byte_at_position(seed, target_start + offset))
        .collect();
    String::from_utf8(result).unwrap()
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let params = parse_input(args.get(1).unwrap());

    let solution_one = solution_star_one(&params);
    println!("Solution Star One: {}", solution_one);

    let solution_two = solution_star_two(&params);
    println!("Solution Star Two: {}", solution_two);
}
