fn takes(s: String) {
    println!("sahiplik geldi: {s}");
}

fn borrows(s: &str) {
    println!("sadece baktim: {s}");
}

fn changes(s: &mut String) {
    s.push('!');
}

fn main() {
    let mut name = String::from("rust");

    borrows(&name);
    changes(&mut name);

    takes(name);

    // name artik kullanilamaz.
    // println!("{name}");
}

