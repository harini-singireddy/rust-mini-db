pub mod concurrent;
pub mod parser;
pub mod query;
pub mod shared;
pub mod storage;
pub mod store;
pub mod tx;

use crate::parser::Command;
use crate::storage::{Storage, StorageError};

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
