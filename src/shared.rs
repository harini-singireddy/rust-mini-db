use std::cell::RefCell;
use std::rc::Rc;

use crate::storage::{MemoryStorage, Storage};

/// A shared, read-only view of a storage backend.
/// Multiple owners can hold an `Rc<MemoryStorage>` and read it.
pub type SharedStore = Rc<MemoryStorage>;

pub fn share(storage: MemoryStorage) -> SharedStore {
    Rc::new(storage)
}

/// A shared, mutable counter using `Rc<RefCell<T>>`.
/// Multiple owners can mutate the same value (single-threaded only).
#[derive(Clone)]
pub struct SharedCounter {
    inner: Rc<RefCell<usize>>,
}

impl SharedCounter {
    pub fn new() -> Self {
        SharedCounter {
            inner: Rc::new(RefCell::new(0)),
        }
    }

    pub fn increment(&self) {
        *self.inner.borrow_mut() += 1;
    }

    pub fn value(&self) -> usize {
        *self.inner.borrow()
    }

    pub fn strong_count(&self) -> usize {
        Rc::strong_count(&self.inner)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn rc_clone_shares_ownership() {
        let mut m = MemoryStorage::new();
        m.set("a", "1").unwrap();
        let shared = share(m);
        let clone = Rc::clone(&shared);
        assert_eq!(Rc::strong_count(&shared), 2);
        assert_eq!(shared.get("a"), Some("1"));
        assert_eq!(clone.get("a"), Some("1"));
        drop(clone);
        assert_eq!(Rc::strong_count(&shared), 1);
    }

    #[test]
    fn refcell_allows_mutation_through_shared_ref() {
        let counter = SharedCounter::new();
        let c2 = counter.clone();
        counter.increment();
        c2.increment();
        assert_eq!(counter.value(), 2);
        assert_eq!(counter.strong_count(), 2);
    }

    #[test]
    #[should_panic]
    fn double_borrow_mut_panics() {
        let cell = RefCell::new(5);
        let _a = cell.borrow_mut();
        let _b = cell.borrow_mut(); // panics at runtime
    }
}
