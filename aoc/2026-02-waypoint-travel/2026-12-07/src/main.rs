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

    let result = challenge(&content);
    println!("{}", result);
}

fn challenge(input: &str) -> i32 {
    // Implement the challenge logic here
    let mut distance = 0;

    // Count number of each color
    let mut color_count = [0; 6];
    for c in input.chars() {
        match c {
            'r' => color_count[0] += 1,
            'o' => color_count[1] += 1,
            'y' => color_count[2] += 1,
            'g' => color_count[3] += 1,
            'b' => color_count[4] += 1,
            'v' => color_count[5] += 1,
            _ => (),
        }
    }

    let mut sorted_input = input.chars().collect::<Vec<char>>();

    // For each pair of colors in the input, calculate the steps to the next color
    // abcd will be split in ab, bc, cd pairs
    let binding = input.chars().collect::<Vec<char>>();
    let pairs = binding.windows(2);
    for pair in pairs {
        let current = match pair[0] {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            _ => continue,
        };
        let next = match pair[1] {
            'r' => Color::Red,
            'o' => Color::Orange,
            'y' => Color::Yellow,
            'g' => Color::Green,
            'b' => Color::Blue,
            'v' => Color::Violet,
            _ => continue,
        };
        let steps = steps_to_next_color(current, next);
        println!("Steps from {:?} to {:?}: {}", current, next, steps);
        distance += steps;
    }
    distance as i32
}

#[derive(Copy, Clone, Debug, PartialEq)]
enum Color {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}
// Loop of roygbv colors: red, orange, yellow, green, blue, violet
const ROYGBV: [Color; 6] = [
    Color::Red,
    Color::Orange,
    Color::Yellow,
    Color::Green,
    Color::Blue,
    Color::Violet,
];

fn steps_to_next_color(current: Color, next: Color) -> usize {
    if current == next {
        return ROYGBV.len();
    }
    let current_index = ROYGBV.iter().position(|&c| c == current).unwrap();
    let next_index = ROYGBV.iter().position(|&c| c == next).unwrap();
    (next_index + ROYGBV.len() - current_index) % ROYGBV.len()
}

#[test]
fn test_steps_to_next_color() {
    assert_eq!(steps_to_next_color(Color::Red, Color::Orange), 1);
    assert_eq!(steps_to_next_color(Color::Red, Color::Yellow), 2);
    assert_eq!(steps_to_next_color(Color::Red, Color::Violet), 5);
    assert_eq!(steps_to_next_color(Color::Violet, Color::Red), 1);
    assert_eq!(steps_to_next_color(Color::Orange, Color::Blue), 3);
    assert_eq!(steps_to_next_color(Color::Blue, Color::Blue), 6);
    assert_eq!(steps_to_next_color(Color::Blue, Color::Violet), 1);
    assert_eq!(steps_to_next_color(Color::Violet, Color::Blue), 5);
}
