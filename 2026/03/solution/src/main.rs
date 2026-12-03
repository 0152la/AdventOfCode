const CHAR_TREE: char = '#';
const CHAR_EMPTY: char = '.';

struct Grid {
    data: Vec<Vec<bool>>,
    width: usize,
    height: usize,
}

impl Grid {
    pub fn new(data: Vec<String>) -> Self {
        let mut grid_data = Vec::new();

        for row in &data {
            let mut row_data = Vec::new();
            for c in row.chars() {
                match c {
                    CHAR_TREE => row_data.push(true),
                    CHAR_EMPTY => row_data.push(false),
                    _ => panic!("Unexpected input {c}!"),
                }
            }
            grid_data.push(row_data);
        }

        Self {
            data: grid_data,
            width: data[0].len(),
            height: data.len(),
        }
    }
}

// Part 1
fn is_square(forest: &Grid, x: usize, y: usize, len: usize) -> bool {
    if !forest.data[x][y] {
        return false;
    }
    if !forest.data[x][y + len] {
        return false;
    }
    if !forest.data[x + len][y] {
        return false;
    }
    if !forest.data[x + len][y + len] {
        return false;
    }
    true
}

fn count_grids(data: Vec<String>) -> u32 {
    let forest = Grid::new(data);
    let mut grid_count = 0;
    for x in 0..(forest.width - 1) {
        for y in 0..(forest.height - 1) {
            for len in 1..(std::cmp::min(forest.width - x, forest.height - y)) {
                if is_square(&forest, x, y, len) {
                    grid_count += 1;
                }
            }
        }
    }
    grid_count
}

// Part 2
fn is_square_rot(forest: &Grid, x: usize, y: usize, len_x: usize, len_y: usize) -> bool {
    if len_y > x || y + len_x >= forest.height || y + len_x + len_y >= forest.height {
        return false;
    }
    // Source
    if !forest.data[x][y] {
        return false;
    }
    // Top right corner
    if !forest.data[x + len_x][y + len_y] {
        return false;
    }
    // Bottom left corner
    if !forest.data[x - len_y][y + len_x] {
        return false;
    }
    // Bottom right corner -- opposite source
    if !forest.data[x + len_x - len_y][y + len_y + len_x] {
        return false;
    }
    true
}

fn count_grids_rot(data: Vec<String>) -> u32 {
    let forest = Grid::new(data);
    let mut grid_count = 0;
    for x in 0..(forest.width - 1) {
        for y in 0..(forest.height - 1) {
            for len_x in 1..(forest.width - x) {
                for len_y in 0..(forest.height - y) {
                    if is_square_rot(&forest, x, y, len_x, len_y) {
                        grid_count += 1;
                    }
                }
            }
        }
    }
    grid_count
}

// Utility
fn parse_input(file_name: String) -> String {
    std::fs::read_to_string(&file_name)
        .unwrap_or_else(|err| {
            eprintln!("Error parsing file {file_name} : {err}");
            std::process::exit(1);
        })
        .trim_end()
        .to_string()
}

fn parse_lines(data: String) -> Vec<String> {
    let mut lines = Vec::new();
    for l in data.lines() {
        lines.push(l.to_string());
    }
    lines
}

fn main() {
    let input_file = match std::env::args().nth(1) {
        Some(s) => s,
        _ => "./inputs/input".to_string(),
    };
    let data = parse_input(input_file);
    let data = parse_lines(data);

    let p1 = count_grids(data.clone());
    println!("PART 1 {p1}");

    let p2 = count_grids_rot(data);
    println!("PART 2 {p2}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_p1() {
        let test_data = vec![
            // Name, width, height, grids
            ("p1_ex1_1", 5, 5, 1),
            ("p1_ex1_2", 5, 5, 1),
            ("p1_ex1_3", 5, 5, 1),
            ("p1_ex1_4", 5, 5, 1),
            ("p1_ex2_1", 4, 4, 2),
            ("p1_ex2_2", 5, 5, 2),
            ("p1_ex2_3", 7, 7, 2),
            ("p1_ex2_4", 5, 5, 2),
            ("p1_ex5", 5, 5, 5),
            ("p1_ex30", 5, 5, 30),
        ];
        let base_path = "./inputs/";
        for t in test_data {
            println!("Running {0}...", t.0);
            let data = parse_input(format!("{base_path}{0}", t.0));
            let data = parse_lines(data);
            let forest = Grid::new(data.clone());
            assert_eq!(forest.width, t.1);
            assert_eq!(forest.height, t.2);

            let grids = count_grids(data);
            assert_eq!(grids, t.3);
        }
    }

    #[test]
    fn test_p2() {
        let test_data = vec![
            // Name, width, height, grids
            ("p2_ex1_1", 5, 5, 1),
            ("p2_ex1_2", 5, 5, 1),
            ("p2_ex1_3", 5, 5, 1),
            ("p2_ex1_4", 7, 7, 1),
            ("p2_ex6_1", 7, 7, 6),
            ("p2_ex6_2", 7, 7, 6),
            ("p2_ex5", 5, 5, 5),
            ("p2_ex196", 7, 7, 196),
        ];
        let base_path = "./inputs/";
        for t in test_data {
            println!("Running {0}...", t.0);
            let data = parse_input(format!("{base_path}{0}", t.0));
            let data = parse_lines(data);
            let forest = Grid::new(data.clone());
            assert_eq!(forest.width, t.1);
            assert_eq!(forest.height, t.2);

            let grids = count_grids_rot(data);
            assert_eq!(grids, t.3);
        }
    }
}
