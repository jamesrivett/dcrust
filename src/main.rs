use std::env;
use std::fs;
use std::io;
use std::io::Write;
use serde_json;
mod bitwarden;
use bitwarden::BitwardenVault;

fn main() -> Result<(), Box<dyn std::error::Error>>{
    // grab file path from first arg 
    let args: Vec<String> = env::args().collect();
    let file = &args[1];

    println!("Decrypting vault file: {file}");

    let file_data: String = fs::read_to_string(file)?;

    let vault: BitwardenVault = serde_json::from_str(&file_data)?;
    // bitwarden::print_vault(vault);
    
    print!("Vault encryption password:");
    io::stdout().flush()?;

    let vault_pass: String = rpassword::read_password()?;

    Ok(())
}
