use rust_mini_db::concurrent::{channel_apply, concurrent_writes, new_shared};
use rust_mini_db::parser::Command;

fn main() {
    // Shared-state concurrency: 4 threads write 10 keys each.
    let store = new_shared();
    let total = concurrent_writes(store, 4, 10).unwrap();
    println!("after concurrent writes: {} entries", total);

    // Message-passing: producers send batches, one consumer applies them.
    let store = new_shared();
    let batches = vec![
        vec![Command::Set("x".into(), "1".into())],
        vec![Command::Set("y".into(), "2".into())],
        vec![Command::Set("z".into(), "3".into())],
    ];
    let total = channel_apply(store, batches).unwrap();
    println!("after channel batches: {} entries", total);
}
