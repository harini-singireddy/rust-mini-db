use rust_mini_db::parser::{parse, Command};
use rust_mini_db::store::Store;

fn main() {
    let mut store = Store::new();

    let lines = [
        "SET name Rust",
        "GET name",
        "DEL name",
        "GET name",
        "SET broken",
        "FOO bar",
        "",
    ];

    for line in lines {
        match parse(line) {
            Ok(Command::Set(k, v)) => {
                store.insert(k, v);
                println!("SET ok");
            }
            Ok(Command::Get(k)) => match store.get(&k) {
                Some(v) => println!("{} = {}", k, v),
                None => println!("{} not found", k),
            },
            Ok(Command::Del(k)) => match store.remove(&k) {
                Some(_) => println!("DEL ok"),
                None => println!("{} not found", k),
            },
            Ok(Command::Invalid(cmd)) => println!("unknown command: {}", cmd),
            Err(e) => println!("parse error: {}", e),
        }
    }
}
