use std::collections::HashMap;
use std::env;
use std::fs;
use std::process;

fn main() {
    let args: Vec<String> = env::args().collect();

    if args.len() < 2 {
        eprintln!("Usage: {} <input_file>", args[0]);
        process::exit(1);
    }

    let filename = &args[1];
    let content = fs::read_to_string(filename).unwrap_or_else(|err| {
        eprintln!("Error reading file '{}': {}", filename, err);
        process::exit(1);
    });

    let lines = content.lines().collect::<Vec<&str>>();
    let result = challenge(lines);
    println!("{}", result);
}

fn challenge(input: Vec<&str>) -> i32 {
    // Implement the challenge logic here
    let input_as_ints = input
        .iter()
        .map(|s| s.parse::<i32>().unwrap_or(0))
        .collect::<Vec<i32>>();
    let ranked: HashMap<String, i32> = rank_occurances_of_chars(input_as_ints);

    let mut total = 1;

    // Get first 3 most frequent characters
    let mut ranked_vec = ranked.iter().collect::<Vec<(&String, &i32)>>();
    ranked_vec.sort_by(|a, b| b.1.cmp(a.1));
    for (value, count) in ranked_vec.iter().rev().take(3) {
        println!("{}: {}", value, count);
        total *= value.parse::<i32>().unwrap_or(1);
    }
    total
}

fn rank_occurances_of_chars(input: Vec<i32>) -> HashMap<String, i32> {
    let mut counts = HashMap::new();
    for item in input {
        *counts.entry(item.to_string()).or_insert(0) += 1;
    }
    counts
}
