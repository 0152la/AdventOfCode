use regex::Regex;
use std::collections::HashMap;

const POS_RE: &str = r"(\w+) is at (\d+),(\d+)";
const OFF_RE: &str = r"(\w+) is ([+-]\d+),([+-]\d+) from (\w+)";
const MID_RE: &str = r"(\w+) is between (\w+) and (\w+)";
const TARGET: &str = "SHOVEL";

#[derive(Debug)]
enum Loc<'a> {
    Pos(u32, u32),
    Off(&'a str, i32, i32),
    Mid(&'a str, &'a str),
}

type Coms<'a> = HashMap<&'a str, Loc<'a>>;

fn parse_commands(data: &str) -> Coms<'_> {
    let mut res = HashMap::new();

    let re_pos = Regex::new(POS_RE).unwrap();
    let re_off = Regex::new(OFF_RE).unwrap();
    let re_mid = Regex::new(MID_RE).unwrap();
    for line in data.lines() {
        if let Some((_, [node, str_x, str_y])) = re_pos.captures(line).map(|caps| caps.extract()) {
            let coords: Vec<u32> = vec![str_x, str_y]
                .into_iter()
                .map(|s| s.parse().unwrap())
                .collect();
            let loc = Loc::Pos(coords[0], coords[1]);
            res.insert(node, loc);
        } else if let Some((_, [node, str_ox, str_oy, node_from])) =
            re_off.captures(line).map(|caps| caps.extract())
        {
            let offs: Vec<i32> = vec![str_ox, str_oy]
                .into_iter()
                .map(|s| s.parse().unwrap())
                .collect();
            let loc = Loc::Off(&node_from, offs[0], offs[1]);
            res.insert(node, loc);

            if !res.contains_key(node_from) {
                res.insert(node_from, Loc::Off(&node, -offs[0], -offs[1]));
            }
        } else if let Some((_, [node, node_a, node_b])) =
            re_mid.captures(line).map(|caps| caps.extract())
        {
            res.insert(node, Loc::Mid(node_a, node_b));
        } else {
            panic!("Unhandled input {line}")
        };
    }
    res
}

fn solve_node(node: &str, coms: &mut Coms) -> (u32, u32) {
    let (x, y) = match coms[node] {
        Loc::Pos(x, y) => return (x, y),
        Loc::Off(on, ox, oy) => {
            let (on_x, on_y) = solve_node(on, coms);
            (
                on_x.checked_add_signed(ox).unwrap(),
                on_y.checked_add_signed(oy).unwrap(),
            )
        }
        Loc::Mid(na, nb) => {
            let (xa, ya) = solve_node(na, coms);
            let (xb, yb) = solve_node(nb, coms);
            ((xa + xb) / 2, (ya + yb) / 2)
        }
    };

    *coms.get_mut(node).unwrap() = Loc::Pos(x, y);
    (x, y)
}

fn find_id(id: &str, data: String) -> (u32, u32) {
    let mut coms = parse_commands(&data);
    assert!(coms.contains_key(id));
    solve_node(id, &mut coms)
}

fn find_shovel(data: String) -> (u32, u32) {
    find_id(TARGET, data)
}

fn parse_input(file_name: &str) -> String {
    std::fs::read_to_string(&file_name)
        .unwrap_or_else(|err| {
            eprintln!("Error parsing file {file_name} : {err}");
            std::process::exit(1);
        })
        .trim_end()
        .to_string()
}

fn main() {
    let input_file = match std::env::args().nth(1) {
        Some(s) => s,
        _ => "./inputs/input".to_string(),
    };
    let data = parse_input(&input_file);
    let p1 = find_shovel(data.clone());
    let p2 = find_id("X", data);
    println!("PART 1 {p1:?} -- PART 2 {p2:?}");
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_p1() {
        let ex = "./inputs/example";
        let data = parse_input(ex);
        assert_eq!(find_shovel(data), (10185, 13797));
    }

    #[test]
    fn test_p2() {}
}
