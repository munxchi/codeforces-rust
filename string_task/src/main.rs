use std::io;

fn main() {
    let mut buf = String::new();
    io::stdin().read_line(&mut buf).unwrap();

    let res: String = buf
        .trim()
        .chars()
        .filter(|&x| !matches!(x.to_ascii_lowercase(), 'a' | 'e' | 'i' | 'o' | 'u' | 'y'))
        .map(|x| format!(".{}", x.to_ascii_lowercase()))
        .collect();

    println!("{}", res);
}
