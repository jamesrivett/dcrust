use std::env;
use std::fs;
use serde_json::{Value};

fn main() {
    // grab file path from first arg 
    let args: Vec<String> = env::args().collect();
    let file = &args[1];

    println!("Decrypting vault file: {file}");

    // serialize to json object
    let contents: String = fs::read_to_string(file)
        .expect("Should have been able to read the file");
    let json: Value = serde_json::from_str(&contents)
        .expect("Wasn't able to parse file into json object");

    // extract values from json object
    let encrypted: bool = json["encrypted"]
        .as_bool().expect("wasn't able to read \"encrypted\" from json");
    println!("encrypted: {}", encrypted);
    let password_protected: bool = json["passwordProtected"]
        .as_bool().expect("wasn't able to read \"passwordProtected\" from json");
    println!("password_protected: {}", password_protected);
    // salt
    // kdfType
    // kdfIterations
}
