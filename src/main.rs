use rust_mini_db::store::Store;

fn main() {
    let mut store = Store::new();
    store.insert("name".to_string(), "Rust".to_string());
    store.insert("topic".to_string(), "ownership".to_string());

    if let Some(v) = store.get("name") {
        println!("name = {}", v);
    }

    match store.remove("topic") {
        Some(v) => println!("removed topic = {}", v),
        None => println!("topic not found"),
    }

    println!("entries remaining: {}", store.len());
}
