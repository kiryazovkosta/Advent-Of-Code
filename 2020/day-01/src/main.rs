const TARGET: i32 = 2020;

fn main() -> std::io::Result<()> {    
    let mut numbers: Vec<i32> = std::fs::read_to_string("src/files/01.txt")?
        .lines()
        .map(|line| line.trim().parse().unwrap())
        .collect();

    numbers.sort();

    println!("Firts value is: {}", first(&numbers));
    println!("Second value is: {}", second(&numbers));
    
    Ok(())
}

fn first(numbers: &Vec<i32>) -> i32 {
    let mut val = 0;
    let mut left = 0;
    let mut right = numbers.len() - 1;
    while left < right {
        let sum = numbers[left] + numbers[right];
        if sum == TARGET {
            val = numbers[left] * numbers[right];
            break;
        } else if sum < TARGET {
            left += 1
        } else {
            right -= 1
        }
    }

    val
}

fn second(numbers: &Vec<i32>) -> i32 {

    for i in 0..=numbers.len() - 2 {
        if i > 0 && numbers[i] == numbers[i-1] {
            continue;
        }

        let mut left= i + 1;
        let mut right = numbers.len() - 1;
        while left < right {
            let current_sum = numbers[i] + numbers[left] + numbers[right];
            if current_sum == TARGET{
                return numbers[i] * numbers[left] * numbers[right];
            }
            else if current_sum < TARGET {
                left += 1;
            }
            else {
                right -= 1
            }
        }
    }

    -1
}