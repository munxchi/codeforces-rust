use std::io;

fn main() {
    let mut buf = String::new();
    io::stdin().read_line(&mut buf).unwrap();

    let n: u8 = buf.trim().parse().unwrap();

    let words: Vec<String> = (0..n)
        .map(|_| {
            buf.clear();
            io::stdin().read_line(&mut buf).unwrap();
            buf.trim().to_string()
        })
        .collect();

    for word in words {
        if word.len() <= 10 {
            println!("{}", word);
        } else {
            let mut word_iter = word.chars();
            println!(
                "{}{}{}",
                word_iter.next().unwrap(),
                word.len() - 2,
                word_iter.next_back().unwrap()
            );
        }
    }
}
