use std::env;
use std::fs;

fn main() {
    let args: Vec<String> = env::args().collect();
    let file = &args[1];

    println!("File: {file}");

    let contents = fs::read_to_string(file)
        .expect("Should have been able to read the file");

    println!("{contents}");
}
