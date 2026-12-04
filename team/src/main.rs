use std::io;

fn main() {
    let mut buf = String::new();
    io::stdin().read_line(&mut buf).unwrap();

    let n: u16 = buf.trim().parse().unwrap();

    let mut count = 0;
    for _ in 0..n {
        buf.clear();
        io::stdin().read_line(&mut buf).unwrap();

        if buf
            .split_whitespace()
            .map(|x| x.parse::<u8>().unwrap())
            .filter(|&x| x == 1)
            .count()
            >= 2
        {
            count += 1;
        }
    }

    println!("{}", count);
}
