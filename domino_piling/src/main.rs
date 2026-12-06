use std::io;

fn main() {
    let mut buf = String::new();
    io::stdin().read_line(&mut buf).unwrap();

    let (m, n) = buf.trim().split_once(' ').unwrap();

    let m: usize = m.parse().unwrap();
    let n: usize = n.parse().unwrap();

    println!("{}", (m * n) / 2);
}
