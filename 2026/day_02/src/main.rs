use std::fs::File;
use std::io::prelude::*;
use std::path::Path;
use std::collections::HashMap;

fn main() {
    let colors: [char; 6] = ['r', 'v', 'b', 'g', 'y', 'o']; 

    let file_path = concat!(env!("CARGO_MANIFEST_DIR"), "/src/files/input.txt");
        

    let path = Path::new(file_path);
    let display = path.display();

    let mut file = match File::open(&path) {
        Err(why) => panic!("couldn't open {}: {}", display, why),
        Ok(file) => file,
    };

    let mut s = String::new();
    match file.read_to_string(&mut s) {
        Err(why) => panic!("couldn't read {}: {}", display, why),
        Ok(_) => println!("{} contains:\n{}", display, s),
    }

    let mut chars: Vec<char> = s.chars().collect();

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

        //println!("First: {} => {} {} Next: {} => {} {} = Diff {}", i, chars[i], first_score, i + 1, chars[i + 1], second_score, diff);

        total_sum += diff;
    }

    return total_sum;
}
