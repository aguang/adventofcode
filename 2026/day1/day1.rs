use std::{
    fs::File
};
use std::io::{self, BufRead, BufReader};
use std::collections::HashMap;
use std::time::Instant;

fn main() -> io::Result<()> {
    let start = Instant::now(); // Start timer

    // Open the input file
    let input_file = File::open("input.txt")?;
    // example solution: 76, 57, 43 are 3 most common
    // multiply together: 186276
    let reader = BufReader::new(input_file);

    // Create hashmap to count occurrences
    let mut counts: HashMap<i32, usize> = HashMap::new();

    for line in reader.lines() {
        let line = line?;  // Handle each line safely
        if let Ok(num) = line.parse::<i32>() {
            *counts.entry(num).or_insert(0) += 1;
        } else {
            eprintln!("Skipping line due to parse error: {}", line);
        }
    }

    // part1

    let sorted_counts: Vec<(&i32, &usize)> = counts.iter().collect();
    let mut sorted_counts = sorted_counts;
    sorted_counts.sort_by(|a, b| b.1.cmp(a.1)); // Sort by count in descending order

    // Take the top 3 most common numbers and calculate their product
    let product: i32 = sorted_counts.iter().take(3).map(|(num, _)| **num).product();
    println!("product: {:?}", product);

    // part2
    sorted_counts.sort_by(|a, b| a.1.cmp(b.1));
    let product2: i32 = sorted_counts.iter().take(3).map(|(num, _) | **num).product();
    println!("product part 2: {:?}", product2);

    let total_duration = start.elapsed(); // Total time

        // Print benchmark times
        println!("Benchmark Results: {:?}", total_duration);

    Ok(())
}