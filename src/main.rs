use rust_mini_db::parser::parse;
use rust_mini_db::run_command;
use rust_mini_db::storage::MemoryStorage;

fn main() {
    let mut storage = MemoryStorage::new();
    let lines = ["SET name Rust", "GET name", "DEL name", "GET name"];
    for line in lines {
        match parse(line) {
            Ok(cmd) => match run_command(&mut storage, cmd) {
                Ok(msg) => println!("{}", msg),
                Err(e) => println!("storage error: {}", e),
            },
            Err(e) => println!("parse error: {}", e),
        }
    }
}
