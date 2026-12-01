use std::env;
use std::fs;
use std::process;

use intmap::{IntMap};

fn count_instances(mut data: Vec<String>) -> u64 {
    data.sort();
    let data = data.iter().map(|s| s.parse::<u64>().unwrap()).collect::<Vec<_>>();

    let mut intmap: IntMap<u64, Vec<u64>> = IntMap::new();

    let mut counter = 0;
    let mut prev_i = data[0];
    for i in data {
        if i == prev_i {
            counter += 1;
        }
        else {
            intmap.entry(counter).or_insert_with(Vec::new).push(prev_i);
            counter = 1;
            prev_i = i;
        }
    }

    let mut keys = IntMap::keys(&intmap).collect::<Vec<_>>();
    keys.sort();

    let mut ids = Vec::new();
    let limit = 3;

    // Delete `rev` for part 2
    for k in keys.iter().rev() {
        ids.append(intmap.get_mut(*k).unwrap());
        if ids.len() >= limit
        {
            break;
        }
    }

    ids.iter().product()
}

fn parse_input(file_name: String) -> Vec<String> {
    let file_contents = fs::read_to_string(&file_name).unwrap_or_else(|err| {
        eprintln!("Error parsing file {file_name} : {err}");
        process::exit(1);
    });

    let mut res = Vec::new();
    for line in file_contents.lines() {
        res.push(line.to_string());
    }

    res
}

fn main() {
    let input_file = match env::args().nth(1) {
        Some(s) => s,
        _ => "/inputs/input".to_string(),
    };
    let data = parse_input(input_file);
    let res = count_instances(data);
    println!("RESULT {res}");
}
