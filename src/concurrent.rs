use std::sync::{mpsc, Arc, Mutex};
use std::thread;

use crate::parser::Command;
use crate::run_command;
use crate::storage::{MemoryStorage, Storage, StorageError};

/// A thread-safe shared store: Arc for shared ownership, Mutex for synchronized access.
pub type SharedStore = Arc<Mutex<MemoryStorage>>;

pub fn new_shared() -> SharedStore {
    Arc::new(Mutex::new(MemoryStorage::new()))
}

/// Spawn `n` threads, each issuing `commands_per_thread` SET commands
/// against the shared store. Returns the total number of entries after joining.
pub fn concurrent_writes(store: SharedStore, n: usize, commands_per_thread: usize) -> Result<usize, StorageError> {
    let mut handles = Vec::with_capacity(n);
    for t in 0..n {
        let store = Arc::clone(&store);
        handles.push(thread::spawn(move || {
            for i in 0..commands_per_thread {
                let key = format!("t{}:k{}", t, i);
                let value = format!("v{}", i);
                let cmd = Command::Set(key, value);
                let mut guard = store.lock().unwrap();
                let _ = run_command(&mut *guard, cmd);
            }
        }));
    }
    for h in handles {
        h.join().expect("worker thread panicked");
    }
    let guard = store.lock().unwrap();
    Ok(guard.len())
}

/// Use a channel: workers send commands, a single consumer applies them.
pub fn channel_apply(store: SharedStore, batches: Vec<Vec<Command>>) -> Result<usize, StorageError> {
    let (tx, rx) = mpsc::channel::<Vec<Command>>();
    let mut handles = Vec::new();
    for batch in batches {
        let tx = tx.clone();
        handles.push(thread::spawn(move || {
            let _ = tx.send(batch);
        }));
    }
    drop(tx); // close the channel so the consumer's recv loop ends

    // Single consumer applies all commands.
    for batch in rx {
        let mut guard = store.lock().unwrap();
        for cmd in batch {
            let _ = run_command(&mut *guard, cmd);
        }
    }
    for h in handles {
        h.join().expect("producer thread panicked");
    }
    let guard = store.lock().unwrap();
    Ok(guard.len())
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn concurrent_writes_all_land() {
        let store = new_shared();
        let total = concurrent_writes(store, 4, 10).unwrap();
        assert_eq!(total, 40);
    }

    #[test]
    fn channel_batches_apply() {
        let store = new_shared();
        let batches = vec![
            vec![Command::Set("a".into(), "1".into()), Command::Set("b".into(), "2".into())],
            vec![Command::Set("c".into(), "3".into())],
        ];
        let total = channel_apply(store, batches).unwrap();
        assert_eq!(total, 3);
    }

    #[test]
    fn shared_store_is_send_and_sync() {
        fn assert_send_sync<T: Send + Sync>() {}
        assert_send_sync::<SharedStore>();
    }

    #[test]
    fn mutex_poisoning_is_detectable() {
        let m = Arc::new(Mutex::new(0));
        let m2 = Arc::clone(&m);
        let handle = thread::spawn(move || {
            let _guard = m2.lock().unwrap();
            panic!("boom");
        });
        let _ = handle.join(); // thread panicked
        assert!(m.lock().is_err()); // poisoned
    }
}
