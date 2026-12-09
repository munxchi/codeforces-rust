use std::io;

fn main() {
    let mut buf = String::new();
    io::stdin().read_line(&mut buf).unwrap();

    let mut lowercase = 0;
    let mut uppercase = 0;
    for b in buf.trim().bytes() {
        if b.is_ascii_lowercase() {
            lowercase += 1;
        } else {
            uppercase += 1;
        }
    }

    if uppercase > lowercase {
        println!("{}", buf.to_ascii_uppercase());
    } else {
        println!("{}", buf.to_ascii_lowercase());
    }
}
