use std::env;
use std::fs;
use serde_json::{Result, Value};

fn main() -> Result<()>{
    let args: Vec<String> = env::args().collect();
    let file = &args[1];

    println!("Decrypting vault file: {file}");

    let contents = fs::read_to_string(file)
        .expect("Should have been able to read the file");

    let json: Value = serde_json::from_str(&contents)?;
    println!("{json}");

    Ok(())
}
