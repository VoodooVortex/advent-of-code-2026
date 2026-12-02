use std::collections::HashMap;

fn main() {
    let input = include_str!("../../inputs/day01.txt");

    let ans1 = part01(input);
    println!("Day 1 | Part 1: {:?}", ans1);

    let ans2 = part02(input);
    println!("Day 1 | Part 2: {:?}", ans2);
}

fn part01(input: &str) -> i32 {
    let slices: Vec<&str> = input.split('\n').collect();
    let mut freqs = HashMap::new();

    for item in slices {
        *freqs.entry(item).or_insert(0) += 1;
    }

    let mut sorted: Vec<(&&str, &i32)> = freqs.iter().collect();

    sorted.sort_by(|a, b| b.1.cmp(a.1));

    let mut result = 1;
    for (index, &(value, _freq)) in sorted.iter().enumerate() {
        if index == 3 {
            break;
        }
        let value_to_number = value.parse::<i32>().unwrap();
        result *= value_to_number;
    }

    result
}

fn part02(input: &str) -> i32 {
    let slices: Vec<&str> = input.split('\n').collect();
    let mut freqs = HashMap::new();

    for item in slices {
        *freqs.entry(item).or_insert(0) += 1;
    }

    let mut sorted: Vec<(&&str, &i32)> = freqs.iter().collect();

    sorted.sort_by_key(|entry| entry.1);

    let mut result = 1;
    for (index, &(value, _freq)) in sorted.iter().enumerate() {
        if index == 3 {
            break;
        }
        let value_to_number = value.parse::<i32>().unwrap();
        result *= value_to_number;
    }

    result
}
