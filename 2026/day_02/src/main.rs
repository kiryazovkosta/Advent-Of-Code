use std::collections::HashMap;
use utils::read_as_single;

fn main() {
    let colors: [char; 6] = ['r', 'v', 'b', 'g', 'y', 'o']; 

    let input_line = read_as_single("input.txt");
    let mut chars: Vec<char> = input_line.chars().collect();

    let first_sum = calculate(&mut chars);
    println!("First: {}", first_sum);

    chars.sort_by(|a, b| colors.iter().position(|&color| color == *a).unwrap().cmp(&colors.iter().position(|&color| color == *b).unwrap()));
    let second_sum = calculate(&mut chars);
    println!("Second: {}", second_sum);
}

fn calculate(chars: &mut Vec<char>) -> i32 {
    let mut offsets: HashMap<char, i32> = HashMap::<char, i32>::new();
    offsets.insert('r', 1);
    offsets.insert('o', 2);
    offsets.insert('y', 3);
    offsets.insert('g', 4);
    offsets.insert('b', 5);
    offsets.insert('v', 6);

    let mut total_sum: i32 = 0; 
    for i in 0..chars.len() - 1 {
        let mut first_score: i32 = 0;
        let mut second_score: i32 = 0;

        match offsets.get(&chars[i]) {
            Some(c) => first_score = *c,
            None => println!("Offset not found")
        }
        
        match offsets.get(&chars[i + 1]) {
            Some(c) => second_score = *c,
            None => println!("Offset not found")
        }

        let mut diff = 6;
        if first_score != second_score {
            diff = ((second_score - first_score + 5) % 6) + 1;
        }
        
        total_sum += diff;
    }

    return total_sum;
}
