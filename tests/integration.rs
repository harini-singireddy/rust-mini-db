//! Integration tests exercise only the public API of the crate.

use rust_mini_db::parser::{parse, Command};
use rust_mini_db::query::{filter, matching_keys, prefix};
use rust_mini_db::run_command;
use rust_mini_db::storage::{MemoryStorage, Storage};

fn populated() -> MemoryStorage {
    let mut s = MemoryStorage::new();
    s.set("user:1", "alice").unwrap();
    s.set("user:2", "bob").unwrap();
    s.set("post:1", "hello world").unwrap();
    s
}

#[test]
fn end_to_end_set_get_del() {
    let mut s = MemoryStorage::new();
    let cmd = parse("SET name Rust").unwrap();
    assert_eq!(run_command(&mut s, cmd).unwrap(), "SET ok");
    let cmd = parse("GET name").unwrap();
    assert_eq!(run_command(&mut s, cmd).unwrap(), "name = Rust");
    let cmd = parse("DEL name").unwrap();
    assert_eq!(run_command(&mut s, cmd).unwrap(), "DEL ok");
    assert_eq!(s.len(), 0);
}

#[test]
fn prefix_query_returns_borrowed_entries() {
    let s = populated();
    let mut got: Vec<_> = prefix(&s, "user:").collect();
    got.sort();
    assert_eq!(got, vec![("user:1", "alice"), ("user:2", "bob")]);
}

#[test]
fn filter_closure_captures_environment() {
    let s = populated();
    let target = "alice";
    let got: Vec<_> = filter(&s, |_, v| v == target).collect();
    assert_eq!(got, vec![("user:1", "alice")]);
}

#[test]
fn matching_keys_are_sorted() {
    let s = populated();
    let keys = matching_keys(&s, |k, _| k.starts_with("user:"));
    assert_eq!(keys, vec!["user:1", "user:2"]);
}

#[test]
fn parse_errors_are_structured() {
    let err = parse("SET onlykey").unwrap_err();
    assert_eq!(err.to_string(), "missing argument: value");
}

#[test]
fn invalid_command_is_reported() {
    let cmd = parse("FOO bar").unwrap();
    let mut s = MemoryStorage::new();
    assert_eq!(run_command(&mut s, cmd).unwrap(), "unknown command: FOO");
}
