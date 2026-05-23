fn takes_ownership(s: String) {
    println!("aldim: {s}");
}

fn borrows(s: &String) {
    println!("odunc baktim: {s}");
}

fn main() {
    let name = String::from("Ferris");

    borrows(&name);
    println!("hala bende: {name}");

    takes_ownership(name);

    // Bu satir derlenmez, cunku ownership tasindi.
    // println!("{name}");
}

