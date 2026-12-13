use std::env;
use std::fs::File;
use std::io::{BufReader, BufRead};

const GRID_WIDTH: usize = 140;
const GRID_HEIGHT: usize = 140;

#[derive(Clone)]
struct Grid {
    width: usize,
    height: usize,
    cells:Vec<Vec<u8>>,
}

impl Grid {
    fn new() -> Self {
        Self {
            width: GRID_WIDTH,
            height: GRID_HEIGHT,
            cells: vec![vec![b'.'; GRID_WIDTH]; GRID_HEIGHT],
        }
    }

    fn update_cell(&mut self, x: usize, y: usize, value: u8) {
        if x < self.height && y < self.width {
            self.cells[x][y] = value;
        }
    }

    fn get_value(&self, x: usize, y: usize) -> Option<u8> {
        if x < self.height && y < self.width {
            Some(self.cells[x][y])
        } else {
            None
        }
    }

    fn print_grid(&self) {
        for row in &self.cells {
            let line: String = row.iter().copied().map(char::from).collect();
            println!("{}", line);
        }
    }
}

const SHAPES: [u8; 6] = [b'|', b'-', b'F', b'7', b'L', b'J'];

fn connects(tile: u8, direction: u8) -> bool {
    match (tile, direction) {
        (b'|', b'N' | b'S') | (b'-', b'E' | b'W') => true,
        (b'F', b'E' | b'S') | (b'7', b'W' | b'S') => true,
        (b'L', b'N' | b'E') | (b'J', b'N' | b'W') => true,
        _ => false,
    }
}

fn fits(grid: &Grid, x: usize, y: usize, tile: u8) -> bool {
    for (dx, dy, direction, opposite) in [
        (-1isize, 0isize, b'N', b'S'),
        (0, 1, b'E', b'W'),
        (1, 0, b'S', b'N'),
        (0, -1, b'W', b'E'),
    ] {
        let neighbor_x = x as isize + dx;
        let neighbor_y = y as isize + dy;

        if neighbor_x < 0
            || neighbor_y < 0
            || neighbor_x >= grid.height as isize
            || neighbor_y >= grid.width as isize
        {
            if connects(tile, direction) {
                return false;
            }
            continue;
        }

        let neighbor = grid.cells[neighbor_x as usize][neighbor_y as usize];
        if neighbor != b'.' && connects(tile, direction) != connects(neighbor, opposite) {
            return false;
        }
    }

    true
}

fn parse_input(file_path: &str) -> Grid {
    let file = File::open(file_path).expect("Failed to open file");
    let reader = BufReader::new(file);
    let mut grid = Grid::new();
    
    reader.lines().enumerate().for_each(|(x, line)| {
        let line = line.unwrap();
        line.bytes().enumerate().for_each(|(y, c)| {
            grid.update_cell(x, y, c);
        });
    });

    grid
}

fn calculate_cost(grid: &Grid) -> usize {
    let mut print_cost: usize = 0;
    (0..GRID_HEIGHT).for_each(|x|{
        let mut line_sum = 0;
        (0..GRID_WIDTH).for_each(|y|{
            line_sum += match grid.get_value(x, y) {
                Some(b'|') => 2,
                Some(b'-') => 3,
                Some(b'F') => 5,
                Some(b'7') => 7,
                Some(b'L') => 11,
                Some(b'J') => 13,
                _ => 0,
            } * (1 + x + y * 1000);
        });
        print_cost += line_sum;
    });
    print_cost
}

fn solution_star_one(mut grid: Grid) -> usize {
    loop {
        let mut updated = false;

        for x in 0..grid.height {
            for y in 0..grid.width {
                if grid.cells[x][y] == b'.' {
                    let mut candidates = SHAPES
                        .iter()
                        .copied()
                        .filter(|&tile| fits(&grid, x, y, tile));

                    if let Some(tile) = candidates.next() {
                        if candidates.next().is_none() {
                            grid.cells[x][y] = tile;
                            updated = true;
                        }
                    }
                }
            }
        }

        if !updated {
            break;
        }
    }
    calculate_cost(&grid)
}

fn solution_star_two(mut grid: Grid) -> u32 {
3
}

fn main() {
    let args: Vec<String> = env::args().collect();
    let grid = parse_input(&args[1]);

    let star_one = solution_star_one(grid.clone());
    println!("Solution Star One: {}", star_one);

    let star_two = solution_star_two(grid.clone());
    println!("Solution Star Two: {}", star_two);
}
