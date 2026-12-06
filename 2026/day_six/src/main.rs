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

fn solution_star_one(graph: &HashMap<u32, HashSet<u32>>) -> u32 {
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

fn distances_from(graph: &HashMap<u32, HashSet<u32>>, start: u32) -> HashMap<u32, u32> {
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
    distances
}

fn transform((x, y): (i32, i32), orientation: usize) -> (i32, i32) {
    let (x, y) = if orientation / 4 == 0 {
        (x, y)
    } else {
        (y, x)
    };
    match orientation % 4 {
        0 => (x, y),
        1 => (x, -y),
        2 => (-x, y),
        3 => (-x, -y),
        _ => unreachable!(),
    }
}

fn solution_star_two(graph: &HashMap<u32, HashSet<u32>>) -> (u32, u32){
    let mut corners: Vec<_> = graph
        .iter()
        .filter_map(|(&id, neighbors)| (neighbors.len() == 2).then_some(id))
        .collect();
    corners.sort_unstable();

    let origin = corners[0];
    let from_origin = distances_from(graph, origin);
    let side_length = from_origin.values().max().unwrap() / 2;
    let mut adjacent = corners
        .iter()
        .copied()
        .filter(|corner| from_origin[corner] == side_length);
    let x_corner = adjacent.next().unwrap();
    let y_corner = adjacent.next().unwrap();
    let from_x = distances_from(graph, x_corner);
    let from_y = distances_from(graph, y_corner);

    let local = |id| {
        let from_origin = from_origin[&id] as i32;
        let x = (from_origin - from_x[&id] as i32 + side_length as i32) / 2;
        let y = (from_origin - from_y[&id] as i32 + side_length as i32) / 2;
        (x, y)
    };

    let known = [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))];
    let orientation = (0..8)
        .find(|&orientation| {
            let one = transform(local(1), orientation);
            known.iter().all(|&(id, (x, y))| {
                let point = transform(local(id), orientation);
                (47 + point.0 - one.0, 30 + point.1 - one.1) == (x, y)
            })
        })
        .unwrap();
    let one = transform(local(1), orientation);
    let target = transform(local(2026), orientation);
    (
        (47 + target.0 - one.0) as u32,
        (30 + target.1 - one.1) as u32,
    )
}

fn main(){
    let args: Vec<String> = env::args().collect();
    let graph = parse_input(args.get(1).unwrap());

    let star_one = solution_star_one(&graph);
    println!("Solution Star One: {}", star_one);

    let star_two = solution_star_two(&graph);
    println!("Solution Star Two: {:?}", star_two);
}