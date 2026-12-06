use std::{fs::File, io::Read, path::Path};

fn main() {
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

    let operators = s
        .split_whitespace()
        .map(|t| t.trim_matches(|c| c == '[' || c == ']'))
        .collect::<Vec<&str>>();

    let mut unique_values = Vec::<i128>::new();
    for &oper1 in &operators {
        for &oper2 in &operators {
            for &oper3 in &operators {
                let mut total: i128 = 0;
                total = calculate(&mut total, oper1);
                total = calculate(&mut total, oper2);
                total = calculate(&mut total, oper3);
                if !unique_values.contains(&total) {
                    unique_values.insert(unique_values.len(), total);
                }
            }
        }
    }

    println!("First: {}", unique_values.iter().sum::<i128>());
    
}

fn oct(number: i128) -> i128 {
    if number == 0 {
        return 0;
    }

    let mut current = number;
    let mut result =  String::from("");
    while current > 0 {
        let b = current / 8;
        let a = current % 8;
        result.push_str(&a.to_string());
        current = b;
    }
    
    result.chars().rev().collect::<String>().parse().unwrap()
}

fn bksp(number: i128) -> i128 {
    if number < 10 {
        return 0;
    }

    number / 10
}

    fn calculate(number: &mut i128, operator: &str) -> i128 {
        let mut chars = operator.chars();
        match chars.find(|c| ['*', '/', '>', 'o', 'b'].contains(c)) {
            Some('*') => {
                *number *= to_number(chars.as_str());
                *number
            }
            Some('/') => {
                *number /= to_number(chars.as_str());
                *number
            }
            Some('>') => {
                let (from, to) = operator.split_once("->").unwrap();
                *number = to_number(&number.to_string().replace(from, to));
                *number
            }
            Some('o') => {
                *number = oct(*number);
                *number
            }
            Some('b') => {
                *number = bksp(*number);
                *number
            }
            Some(_) => unreachable!("find only returns one of the listed operators"),
            None => {
                *number = format!("{}{}", number, operator).parse::<i128>().unwrap();
                *number
            }
        }
}

fn to_number(s: &str) -> i128 {
    s.parse().unwrap()
}


