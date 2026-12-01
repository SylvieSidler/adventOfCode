use std::error::Error;

mod day1;

const FILE_PATH: &str = "day1.txt";
const TEST: &str = "day1-short.txt";

fn main() -> Result<(), Box<dyn Error>> {
    println!("\n01/12/2026\n\n=== First part ===");
    println!("Example : {}", day1::first_part(TEST)?);
    println!("Result : {}", day1::first_part(FILE_PATH)?);
    println!("\n=== Second part ===");
    println!("Example : {}", day1::second_part(TEST)?);
    println!("Result : {}", day1::second_part(FILE_PATH)?);
    Ok(())
}
