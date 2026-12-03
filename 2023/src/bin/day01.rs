//! Advent of Code 2023 Day 1: Trebuchet

use regex::Regex;
use std::collections::HashMap;

const INPUT: &str = include_str!("../../inputs/day01.txt");

fn main() {
    let numbers = HashMap::from([
        ("one", "o1e"),
        ("two", "t2o"),
        ("three", "thr3ee"),
        ("four", "fo4ur"),
        ("five", "fi5ve"),
        ("six", "si6x"),
        ("seven", "sev7en"),
        ("eight", "ei8ght"),
        ("nine", "ni9ne"),
    ]);

    let re = Regex::new(r"\d").unwrap();
    let mut sum: u64 = 0;
    for line in INPUT.lines() {
        let mut l: String = line.to_string();
        for (key, value) in &numbers {
            l = l.replace(key, value);
        }
        let first = re.find(l.as_str()).unwrap();
        let last = re.find_iter(l.as_str()).last().unwrap();
        sum += format!("{}{}", first.as_str(), last.as_str())
            .parse::<u64>()
            .unwrap()
    }
    println!("sum: {}", sum)
}
