use std::env;
use std::fs::File;
use std::collections::{HashMap, HashSet, VecDeque};
use std::io::{prelude::*, BufReader};

fn parse_input(file_path: &str) -> HashMap<u32, HashSet<u32>> {
    let file = File::open(file_path).unwrap();
    let mut reader = BufReader::new(file);

    let mut content = String::new();
    reader.read_to_string(&mut content).unwrap();

    let mut graph: HashMap<u32, HashSet<u32>> = HashMap::new();

    content.lines().for_each(|line|{
        let (from, to) = line.trim().split_once("-").unwrap();
        let from_num = from.trim().parse::<u32>().unwrap();
        for num in to.split(",") {
            let to_num = num.trim().parse::<u32>().unwrap();
            graph.entry(from_num).or_default().insert(to_num);
            graph.entry(to_num).or_default().insert(from_num);
        }
    });

    graph
}

fn solution_star_one(graph: HashMap<u32, HashSet<u32>>) -> u32 {
    let mut center = None;

    for &start in graph.keys() {
        let mut distances = HashMap::from([(start, 0)]);
        let mut queue = VecDeque::from([start]);

        while let Some(current) = queue.pop_front() {
            let distance = distances[&current];
            for &neighbor in &graph[&current] {
                if let std::collections::hash_map::Entry::Vacant(entry) =
                    distances.entry(neighbor)
                {
                    entry.insert(distance + 1);
                    queue.push_back(neighbor);
                }
            }
        }
        let eccentricity = distances.values().max().copied().unwrap_or(0);

        if center.is_none_or(|(_, best_eccentricity)| eccentricity < best_eccentricity) {
            center = Some((start, eccentricity));
        }
    }

    center.unwrap().0
}

fn main(){
    let args: Vec<String> = env::args().collect();
    let graph = parse_input(args.get(1).unwrap());

    let star_one = solution_star_one(graph.clone());
    println!("Solution Star One: {}", star_one);
}