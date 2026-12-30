//! A small in-memory key-value store built as a phased Rust learning project.
//!
//! The crate is organized into modules:
//! - [`parser`] — parses user input into [`parser::Command`] values
//! - [`storage`] — the [`storage::Storage`] trait and backends
//! - [`query`] — borrowed prefix/filter queries over a storage backend
//! - [`tx`] — a [`tx::Transaction`] that buffers writes until commit
//! - [`shared`] — `Rc`/`RefCell` shared ownership examples
//! - [`concurrent`] — `Arc`/`Mutex`/`mpsc` thread-safe patterns
//!
//! # Example
//!
//! ```
//! use rust_mini_db::parser::{parse, Command};
//! use rust_mini_db::storage::MemoryStorage;
//! use rust_mini_db::run_command;
//!
//! let mut storage = MemoryStorage::new();
//! let cmd = parse("SET greeting hello").unwrap();
//! let out = run_command(&mut storage, cmd).unwrap();
//! assert_eq!(out, "SET ok");
//! ```
#![warn(missing_docs)]

pub mod concurrent;
pub mod parser;
pub mod query;
pub mod shared;
pub mod storage;
pub mod tx;

use crate::parser::Command;
use crate::storage::{Storage, StorageError};

/// Execute a parsed [`Command`] against any [`Storage`] backend.
///
/// Returns a human-readable result string on success, or a [`StorageError`]
/// if the backend fails.
pub fn run_command<S: Storage>(
    storage: &mut S,
    cmd: Command,
) -> Result<String, StorageError> {
    match cmd {
        Command::Set(k, v) => {
            storage.set(&k, &v)?;
            Ok("SET ok".to_string())
        }
        Command::Get(k) => match storage.get(&k) {
            Some(v) => Ok(format!("{} = {}", k, v)),
            None => Ok(format!("{} not found", k)),
        },
        Command::Del(k) => match storage.remove(&k) {
            Some(_) => Ok("DEL ok".to_string()),
            None => Ok(format!("{} not found", k)),
        },
        Command::Invalid(c) => Ok(format!("unknown command: {}", c)),
    }
}

#[cfg(test)]
mod run_command_tests {
    use super::*;
    use crate::storage::MemoryStorage;

    #[test]
    fn set_then_get() {
        let mut s = MemoryStorage::new();
        assert_eq!(run_command(&mut s, Command::Set("a".into(), "1".into())).unwrap(), "SET ok");
        assert_eq!(run_command(&mut s, Command::Get("a".into())).unwrap(), "a = 1");
    }
}
