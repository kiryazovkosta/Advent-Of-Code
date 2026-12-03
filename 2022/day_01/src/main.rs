use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    let filename = "src/input.txt";
    match File::open(filename) {
        Ok(file) => {
            let mut current_value: i32 = 0;
            let mut max_value: i32 = 0;
            let reader = BufReader::new(file);
            for line in reader.lines() {
                let line = line.unwrap();
                let trimmed_line = line.trim();
                if trimmed_line.is_empty() {
                    max_value = max_value.max(current_value);
                    current_value = 0;
                    continue;
                }
                
                current_value += line.parse::<i32>().unwrap();
            }

            max_value = max_value.max(current_value);
            println!("{}", max_value);
        }
        Err(error) => {
            println!("Error opening file {}: {}", filename, error);
        }
    }
}
