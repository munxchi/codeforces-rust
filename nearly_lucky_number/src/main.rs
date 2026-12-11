use std::io;

fn main() {
    let mut buf = String::new();
    io::stdin().read_line(&mut buf).unwrap();

    let n_lucky_digits: u64 = buf
        .trim()
        .bytes()
        .filter(|&b| b == b'4' || b == b'7')
        .count() as u64;

    if n_lucky_digits
        .to_string()
        .bytes()
        .any(|x| x != b'4' && x != b'7')
    {
        println!("NO");
    } else {
        println!("YES");
    }
}
