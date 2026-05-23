use std::collections::HashMap;

fn main() {
    let mut index: HashMap<String, u64> = HashMap::new();

    index.insert("name".to_string(), 0);
    index.insert("city".to_string(), 18);
    index.insert("name".to_string(), 42);

    println!("name son offset: {:?}", index.get("name"));
    println!("city son offset: {:?}", index.get("city"));
}

