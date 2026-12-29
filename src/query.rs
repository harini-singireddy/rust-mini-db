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

/// Return entries matching an arbitrary predicate closure.
/// Takes any `Fn(&str, &str) -> bool` — callable many times, no mutation.
pub fn filter<'a, S, F>(
    storage: &'a S,
    predicate: F,
) -> impl Iterator<Item = (&'a str, &'a str)> + 'a
where
    S: Storage,
    F: Fn(&str, &str) -> bool + 'a,
{
    storage.iter().filter(move |(k, v)| predicate(k, v))
}

/// Count entries whose value has length greater than `n`,
/// built from an iterator chain.
pub fn count_long_values<S: Storage>(storage: &S, n: usize) -> usize {
    storage
        .iter()
        .filter(|(_, v)| v.len() > n)
        .count()
}

/// Collect keys matching a predicate into a sorted Vec.
pub fn matching_keys<S, F>(storage: &S, predicate: F) -> Vec<String>
where
    S: Storage,
    F: Fn(&str, &str) -> bool,
{
    let mut keys: Vec<String> = storage
        .iter()
        .filter(|(k, v)| predicate(k, v))
        .map(|(k, _)| k.to_string())
        .collect();
    keys.sort();
    keys
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::storage::MemoryStorage;

    fn sample() -> MemoryStorage {
        let mut s = MemoryStorage::new();
        s.set("user:1", "alice").unwrap();
        s.set("user:2", "bob").unwrap();
        s.set("post:1", "hello world").unwrap();
        s
    }

    #[test]
    fn prefix_filters_keys() {
        let s = sample();
        let mut got: Vec<_> = prefix(&s, "user:").collect();
        got.sort();
        assert_eq!(got, vec![("user:1", "alice"), ("user:2", "bob")]);
    }

    #[test]
    fn filter_with_closure() {
        let s = sample();
        let got: Vec<_> = filter(&s, |k, _| k.starts_with("user:")).collect();
        assert_eq!(got.len(), 2);
    }

    #[test]
    fn filter_captures_environment() {
        let s = sample();
        let target = "bob";
        let got: Vec<_> = filter(&s, |_, v| v == target).collect();
        assert_eq!(got, vec![("user:2", "bob")]);
    }

    #[test]
    fn count_long_values_works() {
        let s = sample();
        assert_eq!(count_long_values(&s, 3), 2); // "alice" (5), "hello world" (11)
    }

    #[test]
    fn matching_keys_sorted() {
        let s = sample();
        let keys = matching_keys(&s, |k, _| k.starts_with("user:"));
        assert_eq!(keys, vec!["user:1", "user:2"]);
    }
}
