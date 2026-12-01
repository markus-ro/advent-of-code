use std::env;
use std::fs::File;
use std::collections::HashMap;
use std::io::{prelude::*, BufReader};

fn parse_input(file_path: &str) -> Vec<u32>{
    let file = File::open(file_path).unwrap();
    let reader = BufReader::new(file);
    reader.lines().map(|line| line.unwrap().parse::<u32>().unwrap()).collect()
}

fn count_occurences(ids: &Vec<u32>) -> Vec<(u32, u32)> {
    let mut counts: HashMap<u32, u32> = HashMap::new();
    ids.iter().for_each(|el| *counts.entry(*el).or_insert(0) += 1);
    counts.into_iter().collect()
}

fn solution_star_one(ids: &Vec<u32>) -> u32 {
    let mut pairs = count_occurences(ids);
    pairs.sort_by(|a, b| (b.1).cmp(&a.1));
    pairs.get(0).unwrap().0 * pairs.get(1).unwrap().0 * pairs.get(2).unwrap().0
}

fn solution_star_two(ids: &Vec<u32>) -> u32 {
    let mut pairs = count_occurences(ids);
    pairs.sort_by_key(|a| a.1);
    pairs.get(0).unwrap().0 * pairs.get(1).unwrap().0 * pairs.get(2).unwrap().0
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
