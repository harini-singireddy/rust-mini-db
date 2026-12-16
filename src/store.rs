use std::collections::HashMap;

/// An in-memory key-value store.
pub struct Store {
    data: HashMap<String, String>,
}

impl Store {
    /// Create an empty store.
    pub fn new() -> Self {
        Store {
            data: HashMap::new(),
        }
    }

    /// Insert a key-value pair. Returns the previous value if the key existed.
    pub fn insert(&mut self, key: String, value: String) -> Option<String> {
        self.data.insert(key, value)
    }

    /// Get a borrowed view of the value for `key`, if present.
    pub fn get(&self, key: &str) -> Option<&str> {
        self.data.get(key).map(|s| s.as_str())
    }

    /// Remove a key, returning its value if it existed.
    pub fn remove(&mut self, key: &str) -> Option<String> {
        self.data.remove(key)
    }

    /// Number of entries.
    pub fn len(&self) -> usize {
        self.data.len()
    }

    /// True if empty.
    pub fn is_empty(&self) -> bool {
        self.data.is_empty()
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn insert_then_get() {
        let mut store = Store::new();
        assert_eq!(store.insert("a".into(), "1".into()), None);
        assert_eq!(store.get("a"), Some("1"));
    }

    #[test]
    fn insert_returns_previous_value() {
        let mut store = Store::new();
        store.insert("a".into(), "1".into());
        assert_eq!(store.insert("a".into(), "2".into()), Some("1".into()));
        assert_eq!(store.get("a"), Some("2"));
    }

    #[test]
    fn remove_returns_value() {
        let mut store = Store::new();
        store.insert("a".into(), "1".into());
        assert_eq!(store.remove("a"), Some("1".into()));
        assert_eq!(store.get("a"), None);
    }

    #[test]
    fn len_tracks_entries() {
        let mut store = Store::new();
        assert!(store.is_empty());
        store.insert("a".into(), "1".into());
        store.insert("b".into(), "2".into());
        assert_eq!(store.len(), 2);
        store.remove("a");
        assert_eq!(store.len(), 1);
    }
}
