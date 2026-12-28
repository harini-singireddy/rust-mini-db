use crate::storage::{Storage, StorageError};

/// A transaction buffers writes and applies them on commit.
/// Holds a mutable borrow of the storage for lifetime `'a`.
pub struct Transaction<'a, S: Storage> {
    storage: &'a mut S,
    staged: Vec<(String, String)>,
    committed: bool,
}

impl<'a, S: Storage> Transaction<'a, S> {
    pub fn begin(storage: &'a mut S) -> Self {
        Transaction {
            storage,
            staged: Vec::new(),
            committed: false,
        }
    }

    pub fn set(&mut self, key: &str, value: &str) {
        self.staged.push((key.to_string(), value.to_string()));
    }

    pub fn commit(mut self) -> Result<(), StorageError> {
        for (k, v) in &self.staged {
            self.storage.set(k, v)?;
        }
        self.committed = true;
        Ok(())
    }

    pub fn rollback(self) {
        // staged writes are dropped; nothing is applied
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::MemoryStorage;

    #[test]
    fn commit_applies_writes() {
        let mut s = MemoryStorage::new();
        {
            let mut tx = Transaction::begin(&mut s);
            tx.set("a", "1");
            tx.commit().unwrap();
        }
        assert_eq!(s.get("a"), Some("1"));
    }

    #[test]
    fn rollback_discards_writes() {
        let mut s = MemoryStorage::new();
        {
            let mut tx = Transaction::begin(&mut s);
            tx.set("a", "1");
            tx.rollback();
        }
        assert_eq!(s.get("a"), None);
    }
}
