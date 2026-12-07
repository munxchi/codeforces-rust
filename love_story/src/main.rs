use std::io;

fn main() {
    let mut buf = String::new();
    io::stdin().read_line(&mut buf).unwrap();

    let t: usize = buf.trim().parse().unwrap();

    for _ in 0..t {
        buf.clear();
        io::stdin().read_line(&mut buf).unwrap();

        println!(
            "{}",
            buf.chars()
                .zip("codeforces".chars())
                .filter(|(a, b)| a != b)
                .count()
        );
    }
}
