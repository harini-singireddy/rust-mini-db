use rust_mini_db::parser::parse;
use rust_mini_db::query::{filter, matching_keys};
use rust_mini_db::run_command;
use rust_mini_db::shared::{share, SharedCounter};
use rust_mini_db::storage::MemoryStorage;
use rust_mini_db::storage::Storage;
use std::rc::Rc;

fn main() {
    let mut storage = MemoryStorage::new();
    for line in ["SET user:1 alice", "SET user:2 bob", "SET post:1 hello world"] {
        if let Ok(cmd) = parse(line) {
            let _ = run_command(&mut storage, cmd);
        }
    }

    // Closure-based filter
    for (k, v) in filter(&storage, |k, _| k.starts_with("user:")) {
        println!("user entry: {} = {}", k, v);
    }

    // Iterator-chain query
    let keys = matching_keys(&storage, |_, v| v.len() > 4);
    println!("long-value keys: {:?}", keys);

    // Rc shared read-only ownership
    let shared = share(storage);
    let clone = Rc::clone(&shared);
    println!("shared entries: {}", clone.len());

    // Rc<RefCell<T>> shared mutable counter
    let counter = SharedCounter::new();
    let c2 = counter.clone();
    counter.increment();
    c2.increment();
    println!("counter = {}, owners = {}", counter.value(), counter.strong_count());
}
