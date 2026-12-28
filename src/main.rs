use rust_mini_db::parser::parse;
use rust_mini_db::query::prefix;
use rust_mini_db::run_command;
use rust_mini_db::storage::MemoryStorage;

fn main() {
    let mut storage = MemoryStorage::new();
    let lines = ["SET user:1 alice", "SET user:2 bob", "SET post:1 hello"];
    for line in lines {
        if let Ok(cmd) = parse(line) {
            let _ = run_command(&mut storage, cmd);
        }
    }
    for (k, v) in prefix(&storage, "user:") {
        println!("{} = {}", k, v);
    }
}
