use serde::{Deserialize};

#[derive(Deserialize, Debug)]
#[serde(rename_all = "camelCase")]
pub struct BitwardenVault {
    encrypted: bool,
    password_protected: bool,
    salt: String,
    kdf_type: u8,
    kdf_iterations: u32,
    #[serde(rename = "encKeyValidation_DO_NOT_EDIT")]
    enc_key_validation: String,
    data: String,
}

pub fn print_vault(vault: BitwardenVault) {
    println!("\
        encrypted: {} \n\
        password_protected: {} \n\
        salt: {} \n\
        kdf_type: {} \n\
        kdf_iterations: {} \n\
        enc_key_validation: {} \n\
        data: {} \
    ",  vault.encrypted, 
        vault.password_protected,  
        vault.salt, 
        vault.kdf_type, 
        vault.kdf_iterations,
        vault.enc_key_validation,
        vault.data
    );
}