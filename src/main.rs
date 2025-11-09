use std::fs::{File, OpenOptions};
use std::io;
use std::io::{Read, Seek, Write};
use std::path::{Path, PathBuf};
use cli::Args;
use crate::cli::Commands;
use clap::Parser;
use cocoon::Cocoon;
use rpassword::read_password;
use crate::error::CryptError;

mod cli;
mod error;

fn main() {
    let args = Args::parse();
    match args.command {
        Commands::Encrypt {path} => {
            match password_prompt() {
                Ok(password) => crypt(path, args.recursive, true, password),
                Err(e) => println!("Error: {}", e)
            }
        },
        Commands::Decrypt {path} => {
            match password_prompt() {
                Ok(password) => crypt(path, args.recursive, false, password),
                Err(e) => println!("Error: {}", e)
            }
        }
    }
}

fn password_prompt() -> Result<String, CryptError> {
    print!("Enter password: ");
    io::stdout().flush().map_err(|_e| CryptError::UserInputError)?;
    let password_entry_1 = read_password().map_err(|_e| CryptError::UserInputError)?;

    print!("Enter password again: ");
    io::stdout().flush().map_err(|_e| CryptError::UserInputError)?;
    let password_entry_2 = read_password().map_err(|_e| CryptError::UserInputError)?;

    if password_entry_1 == password_entry_2 {
        Ok(password_entry_1)
    } else {
        Err(CryptError::PasswordMismatch)
    }
}

fn crypt(path_str: PathBuf, recursive: bool, encrypt: bool, password: String) {
    let path = Path::new(&path_str);
    if path.exists() {
        if path.is_dir() && recursive {
            let path_str = path.display().to_string();

            let entries = std::fs::read_dir(path)
                .map_err(|_e| CryptError::FileOpenError {path: path_str.clone()}).unwrap();

            for entry in entries {
               match entry {
                   Ok(entry) => {
                       let path = entry.path();
                       if path.is_dir() {
                           crypt(path, true, encrypt, password.clone());
                       } else {
                           crypt(path, false, encrypt, password.clone());
                       }
                   }
                   Err(e) => println!("Error: {}", e)
               }
            }

        } else if path.is_file() {
            if encrypt {
                match encrypt_file(path, "password") {
                    Ok(_) => (),
                    Err(e) => println!("Error: {}", e)
                }
            } else {
                match decrypt_file(path, "password") {
                    Ok(_) => (),
                    Err(e) => println!("Error: {}", e)
                }
            }
        } else {
            println!("Path '{}' is directory without recursive flag", path.display());

        }
    } else {
        println!("Path '{}' does not exist.", path.display());
    }
}

fn open_file(path: &Path) -> Result<File, CryptError> {
    let path_str = path.display().to_string();
    let file = OpenOptions::new().read(true).write(true).open(path)
        .map_err(|_e| CryptError::FileOpenError {path: path_str.clone()})?;
    Ok(file)
}

fn decrypt_file(path : &Path, password: &str) -> Result<(), CryptError> {
    // Open file
    let path_str = path.display().to_string();
    let mut file = open_file(path)?;

    // decrypt data
    let cocoon = Cocoon::parse_only(password.as_bytes());
    let decrypted_data = cocoon.parse(&mut file)
        .map_err(|_e| CryptError::FileParseError {path: path_str.clone()})?;

    // Truncate or overwrite the file.
    file.rewind().map_err(|_e| CryptError::FileTruncateError {path: path_str.clone()})?;
    file.set_len(0).map_err(|_e| CryptError::FileTruncateError {path: path_str.clone()})?;

    // Write the decrypted data back to the file.
    file.write(&decrypted_data).map_err(|_e| CryptError::FileWriteError {path: path_str.clone()})?;
    println!("Decrypted {}", path.display());
    Ok(())
}

fn encrypt_file(path : &Path, password: &str) -> Result<(), CryptError> {
    // Open file
    let path_str = path.display().to_string();
    let mut file = open_file(path)?;

    // Read all data from the file.
    let mut data = Vec::new();
    file.read_to_end(&mut data)
        .map_err(|_e| CryptError::FileParseError {path: path_str.clone()})?;

    // Truncate or overwrite the file.
    file.rewind().map_err(|_e| CryptError::FileTruncateError {path: path_str.clone()})?;
    file.set_len(0).map_err(|_e| CryptError::FileTruncateError {path: path_str.clone()})?;

    // Write the encrypted data back to the file.
    let mut cocoon = Cocoon::new(password.as_bytes());
    cocoon.dump(data, &mut file)
        .map_err(|_e| CryptError::FileWriteError {path: path_str.clone()})?;
    println!("Encrypted {}", path.display());
    Ok(())
}


