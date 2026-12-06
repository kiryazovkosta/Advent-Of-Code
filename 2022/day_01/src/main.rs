use utils::read_as_lines;

fn main() {
    let lines: Vec<String> = read_as_lines("input.txt");

    let mut current_value: i32 = 0;
    let mut max_value: i32 = 0;
    for line in &lines {
        let trimmed_line = line.trim();
        if trimmed_line.is_empty() {
            max_value = max_value.max(current_value);
            current_value = 0;
            continue;
        }

        current_value += trimmed_line.parse::<i32>().unwrap();
    }

    max_value = max_value.max(current_value);
    println!("{}", max_value);
}
