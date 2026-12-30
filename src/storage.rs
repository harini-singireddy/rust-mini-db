use std::collections::HashMap;
use std::fmt;
#[cfg(feature = "file-storage")]
use std::fs;
#[cfg(feature = "file-storage")]
use std::path::PathBuf;

/// Errors from storage backends.
#[derive(Debug)]
pub enum StorageError {
    Io(std::io::Error),
    NotFound(String),
}

impl fmt::Display for StorageError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            StorageError::Io(e) => write!(f, "io error: {}", e),
            StorageError::NotFound(k) => write!(f, "key not found: {}", k),
        }
    }
}

impl std::error::Error for StorageError {}

impl From<std::io::Error> for StorageError {
    fn from(e: std::io::Error) -> Self {
        StorageError::Io(e)
    }
}

/// A pluggable key-value storage backend.
pub trait Storage {
    fn get(&self, key: &str) -> Option<&str>;
    fn set(&mut self, key: &str, value: &str) -> Result<(), StorageError>;
    fn remove(&mut self, key: &str) -> Option<String>;
    fn len(&self) -> usize;
    fn is_empty(&self) -> bool {
        self.len() == 0
    }
    fn iter(&self) -> Box<dyn Iterator<Item = (&str, &str)> + '_>;
}

/// In-memory backend.
pub struct MemoryStorage {
    data: HashMap<String, String>,
}

impl MemoryStorage {
    pub fn new() -> Self {
        MemoryStorage { data: HashMap::new() }
    }
}

impl Default for MemoryStorage {
    fn default() -> Self {
        Self::new()
    }
}

impl Storage for MemoryStorage {
    fn get(&self, key: &str) -> Option<&str> {
        self.data.get(key).map(|s| s.as_str())
    }
    fn set(&mut self, key: &str, value: &str) -> Result<(), StorageError> {
        self.data.insert(key.to_string(), value.to_string());
        Ok(())
    }
    fn remove(&mut self, key: &str) -> Option<String> {
        self.data.remove(key)
    }
    fn len(&self) -> usize {
        self.data.len()
    }
    fn iter(&self) -> Box<dyn Iterator<Item = (&str, &str)> + '_> {
        Box::new(self.data.iter().map(|(k, v)| (k.as_str(), v.as_str())))
    }
}

#[cfg(feature = "file-storage")]
mod file_storage {
    use super::*;

    /// File-backed backend: one `key=value` per line.
    pub struct FileStorage {
        path: PathBuf,
        data: HashMap<String, String>,
    }

    impl FileStorage {
        pub fn open(path: impl Into<PathBuf>) -> Result<Self, StorageError> {
            let path = path.into();
            let mut data = HashMap::new();
            if path.exists() {
                let contents = fs::read_to_string(&path)?;
                for line in contents.lines() {
                    if let Some((k, v)) = line.split_once('=') {
                        data.insert(k.to_string(), v.to_string());
                    }
                }
            }
            Ok(FileStorage { path, data })
        }
        fn flush(&self) -> Result<(), StorageError> {
            let mut out = String::new();
            for (k, v) in &self.data {
                out.push_str(k);
                out.push('=');
                out.push_str(v);
                out.push('\n');
            }
            fs::write(&self.path, out)?;
            Ok(())
        }
    }

    impl Storage for FileStorage {
        fn get(&self, key: &str) -> Option<&str> {
            self.data.get(key).map(|s| s.as_str())
        }
        fn set(&mut self, key: &str, value: &str) -> Result<(), StorageError> {
            self.data.insert(key.to_string(), value.to_string());
            self.flush()
        }
        fn remove(&mut self, key: &str) -> Option<String> {
            let old = self.data.remove(key);
            let _ = self.flush();
            old
        }
        fn len(&self) -> usize {
            self.data.len()
        }
        fn iter(&self) -> Box<dyn Iterator<Item = (&str, &str)> + '_> {
            Box::new(self.data.iter().map(|(k, v)| (k.as_str(), v.as_str())))
        }
    }

    #[cfg(test)]
    mod tests {
        use super::*;

        #[test]
        fn file_roundtrip() {
            let path = std::env::temp_dir().join("rust_mini_db_test.txt");
            let _ = fs::remove_file(&path);
            {
                let mut s = FileStorage::open(&path).unwrap();
                s.set("k", "v").unwrap();
            }
            let s = FileStorage::open(&path).unwrap();
            assert_eq!(s.get("k"), Some("v"));
            let _ = fs::remove_file(&path);
        }
    }
}

#[cfg(feature = "file-storage")]
pub use file_storage::FileStorage;

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn memory_set_get() {
        let mut s = MemoryStorage::new();
        s.set("a", "1").unwrap();
        assert_eq!(s.get("a"), Some("1"));
        assert_eq!(s.len(), 1);
    }

    #[test]
    fn iter_yields_entries() {
        let mut s = MemoryStorage::new();
        s.set("a", "1").unwrap();
        let entries: Vec<_> = s.iter().collect();
        assert_eq!(entries, vec![("a", "1")]);
    }
}
