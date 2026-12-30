//! CLI wrapper: reads commands from stdin and applies them to an in-memory store.

use std::io::{self, BufRead};

use rust_mini_db::parser::parse;
use rust_mini_db::run_command;
use rust_mini_db::storage::MemoryStorage;

fn main() {
    let mut storage = MemoryStorage::new();
    let stdin = io::stdin();
    for line in stdin.lock().lines() {
        let line = match line {
            Ok(l) => l,
            Err(e) => {
                eprintln!("read error: {}", e);
                break;
            }
        };
        if line.trim().eq_ignore_ascii_case("QUIT") {
            break;
        }
        match parse(&line) {
            Ok(cmd) => match run_command(&mut storage, cmd) {
                Ok(msg) => println!("{}", msg),
                Err(e) => eprintln!("storage error: {}", e),
            },
            Err(e) => eprintln!("parse error: {}", e),
        }
    }
}
