use std::{collections::HashMap, fs::read_to_string};


fn main() {
    let file = concat!(env!("CARGO_MANIFEST_DIR"), "/src/files/input.txt");
    let numbers: Vec<i32> = 
        read_to_string(&file)
        .unwrap()
        .lines()
        .map(|s| s.parse::<i32>().unwrap())
        .collect();

    let mut counts:HashMap<i32, i32>  = HashMap::new();
    for number in numbers.iter() {
        match counts.get(number) {
            Some(val) => {
                counts.insert(*number, *val + 1);
            },
            None => {
                counts.insert(*number, 1);
            }
        }
    }

    let mut sorted: Vec<_> = counts.iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(a.1));
    let first_three = &sorted[..std::cmp::min(3, sorted.len())];
    let last_three = &sorted[sorted.len().saturating_sub(3)..];

    let mut first_result = 1;
    for &(&key, _) in first_three {
        first_result *= key;
    }

    let mut last_result = 1;
    for &(&key, _) in last_three {
        last_result *= key;
    }

    println!("First: {first_result}");
    println!("Second: {last_result}");

}
