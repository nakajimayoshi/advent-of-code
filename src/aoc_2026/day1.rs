use std::collections::HashMap;

use crate::meta::get_puzzle_input;

fn part_one(entries: &HashMap<u32, u32>) {
    let mut entries: Vec<_> = entries.iter().map(|(&key, &count)| (key, count)).collect();
    entries.sort_by(|a, b| b.1.cmp(&a.1));
    const MAX: usize = 3;
    let ids: Vec<(u32, u32)> = entries.into_iter().take(MAX).collect();

    let mut result: u32 = 1;
    for (number, _) in ids {
        result *= number;
    }
    println!("{}", result);
}

fn part_two(entries: &HashMap<u32, u32>) {
    let mut entries: Vec<_> = entries.iter().map(|(&key, &count)| (key, count)).collect();
    entries.sort_by(|a, b| a.1.cmp(&b.1));
    const MAX: usize = 3;
    let ids: Vec<(u32, u32)> = entries.into_iter().take(MAX).collect();

    let mut result: u32 = 1;
    for (number, _) in ids {
        result *= number;
    }
    println!("{}", result);
}

pub async fn solution() -> Result<(), Box<dyn std::error::Error>> {
    let input = get_puzzle_input(2026, 1).await?;

    let mut entries = HashMap::new();
    for line in input.lines() {
        let number: u32 = line.parse().expect("invalid number found in input set");
        if let Some(count) = entries.get(&number) {
            entries.insert(number, count + 1);
        } else {
            entries.insert(number, 1);
        }
    }

    part_one(&entries);
    part_two(&entries);

    Ok(())
}
