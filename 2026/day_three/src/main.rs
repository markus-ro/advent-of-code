use std::env;
use std::fs::File;
use std::collections::HashMap;
use std::io::{prelude::*, BufReader};

const SIZE: usize = 141;

fn parse_input(file_path: &str) -> HashMap<(usize, usize), bool> {
    let mut trees: HashMap<(usize, usize), bool> = HashMap::new();
    let file = File::open(file_path).unwrap();
    let reader = BufReader::new(file);

    reader.lines().enumerate().for_each(|(x, line)| {
        line.unwrap().bytes().enumerate().for_each(|(y, sign)|{
            if sign == b'#' {
                trees.insert((x, y), true);
            }
        });
    });

    trees
}

fn solution_star_one(trees: &HashMap<(usize, usize), bool>) -> u32{
    let mut count = 0;
    trees.keys().for_each(|tree|{
        for i in (tree.1 + 1)..SIZE {
            if trees.get(&(tree.0, i)).is_none() {
                continue;
            }
            
            let distance = i - tree.1;
            if trees.get(&(tree.0 + distance, tree.1)).is_none(){
                continue;
            }
            if trees.get(&(tree.0 + distance, i)).is_none(){
                continue;
            }

            count += 1;
        }
    });
    count
}

fn solution_star_two(trees: &HashMap<(usize, usize), bool>) -> u32{
    let mut count = 0;
    trees.keys().for_each(|top_left| {
        for x in (top_left.0)..SIZE {
            for y in (top_left.1 + 1)..SIZE {
                let top_right = (x, y);
                let delta = (top_right.1 - top_left.1, top_right.0 - top_left.0);
                
                if delta.0 == 0 && delta.1 == 0 {
                    continue;
                }
                
                if trees.get(&top_right).is_none() {
                    continue;
                }
                
                if delta.1 > top_left.1 {
                    continue;
                }
                let bottom_left = (top_left.0 + delta.0, top_left.1 - delta.1);
                if trees.get(&bottom_left).is_none() {
                    continue;
                }

                if delta.1 > top_right.1 {
                    continue;
                }
                let bottom_right = (top_right.0 + delta.0, top_right.1 -  delta.1);
                if trees.get(&bottom_right).is_none() {
                    continue;
                }

                count += 1;
            }
        }
    });

    count
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let trees = parse_input(args.get(1).unwrap());

    // Star one
    let star_one = solution_star_one(&trees);
    println!("Solution Star One: {}", star_one);

    // Star two
    let star_two = solution_star_two(&trees);
    println!("Solution Star Two: {}", star_two)
}