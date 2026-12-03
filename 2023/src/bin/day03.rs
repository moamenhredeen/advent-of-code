//! Advent of Code 2023 Day 3: Gear Ratios

const INPUT: &str = include_str!("../../inputs/day03.txt");

#[allow(unused)]
fn main() {
    let mut lines = INPUT.lines();
    let mut previous = lines.next().unwrap().chars().collect::<Vec<char>>();
    let mut current = lines.next().unwrap().chars().collect::<Vec<char>>();
    let mut next = lines.next().unwrap().chars().collect::<Vec<char>>();
    let mut on_number = false;
    let mut is_engine_part = false;
    let mut sum = 0_u32;
    let mut current_number = String::new();

    for line in lines {
        for (i, c) in current.iter().enumerate() {
            if c.is_ascii_digit() {
                if i > 0 && !on_number {
                    is_engine_part =
                        current[i - 1] != '.' || previous[i - 1] != '.' || next[i - 1] != '.';
                }

                is_engine_part = previous[i] != '.' || next[i] != '.';
                current_number.push(*c);
                on_number = true;
            } else {
                if on_number {
                    if is_engine_part
                        || (previous[i] != '.' || current[i] != '.' || next[i] != '.')
                    {
                        let n: u32 = current_number.parse().unwrap();
                        sum += n;
                        println!("ok {}", n);
                    } else {
                        println!("skip {}", current_number);
                    }
                    current_number.clear();
                }

                is_engine_part = false;
                on_number = false;
            }
        }

        previous = current;
        current = next;
        next = line.chars().collect();
    }

    println!("part 1: {}", sum);
}
