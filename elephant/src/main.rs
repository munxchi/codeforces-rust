use std::io;

fn main() {
    let mut buf = String::new();
    io::stdin().read_line(&mut buf).unwrap();

    let x: u32 = buf.trim().parse().unwrap();

    if x <= 5 {
        println!("1");
    } else {
        println!("{}", x.div_ceil(5));
    }
}
