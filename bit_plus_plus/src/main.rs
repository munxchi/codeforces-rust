use std::io;

fn main() {
    let mut buf = String::new();
    io::stdin().read_line(&mut buf).unwrap();

    let n: u8 = buf.trim().parse().unwrap();

    let mut x = 0;
    for _ in 0..n {
        buf.clear();
        io::stdin().read_line(&mut buf).unwrap();

        if buf.contains('+') {
            x += 1;
        } else {
            x -= 1;
        }
    }

    println!("{}", x);
}
