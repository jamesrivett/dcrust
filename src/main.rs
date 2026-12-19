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
    let salt: &str = json["salt"]
        .as_str().expect("wasn't able to get salt string from json");
    println!("salt {}", salt);
    let kdf_type: i64 = json["kdfType"]
        .as_i64().expect("wasn't able to parse int from kdfType in json");
    println!("kdf_type: {}", kdf_type);
    let kdf_iterations: i64 = json["kdfIterations"]
        .as_i64().expect("wasn't able to parse into from kdfIterations in json");
    println!("kdf_iterations: {}", kdf_iterations);
    let enc_key_validation: &str = json["encKeyValidation_DO_NOT_EDIT"]
        .as_str().expect("wasn't able to parse encKeyValidation_DO_NOT_EDIT in json");
    println!("enc_key_validation: {}", enc_key_validation);
    let data : &str = json["data"]
        .as_str().expect("wasn't able to parse data string in json");
    println!("data: {}", data);
}
