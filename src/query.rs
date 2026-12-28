use crate::storage::Storage;

/// Return an iterator over entries whose key starts with `prefix`.
/// The returned references live as long as the borrow of `storage`.
pub fn prefix<'a, S: Storage>(
    storage: &'a S,
    prefix: &str,
) -> impl Iterator<Item = (&'a str, &'a str)> + 'a {
    let prefix = prefix.to_string();
    storage
        .iter()
        .filter(move |(k, _)| k.starts_with(&prefix))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::MemoryStorage;

    #[test]
    fn prefix_filters_keys() {
        let mut s = MemoryStorage::new();
        s.set("user:1", "alice").unwrap();
        s.set("user:2", "bob").unwrap();
        s.set("post:1", "hello").unwrap();

        let mut got: Vec<_> = prefix(&s, "user:").collect();
        got.sort();
        assert_eq!(got, vec![("user:1", "alice"), ("user:2", "bob")]);
    }
}
