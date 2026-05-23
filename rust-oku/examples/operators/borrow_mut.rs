fn normalize(name: &mut String) {
    *name = name.trim().to_lowercase();
}

fn main() {
    let mut name = String::from("  RUST  ");
    normalize(&mut name);
    println!("{name}");
}

