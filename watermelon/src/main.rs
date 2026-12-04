use std::io;

fn main() {
    let mut buf = String::new();
    io::stdin().read_line(&mut buf).unwrap();

    let w: u8 = buf.trim().parse().unwrap();

    if w.is_multiple_of(2) && w > 2 {
        println!("YES");
    } else {
        println!("NO");
    }
}
