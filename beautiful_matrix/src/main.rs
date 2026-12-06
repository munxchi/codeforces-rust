use std::io;

fn main() {
    let mut buf = String::new();

    let mut minimum = 0;
    for row in 1..=5usize {
        buf.clear();
        io::stdin().read_line(&mut buf).unwrap();

        let nums: Vec<&str> = buf.split_whitespace().collect();

        if let Some(col) = nums.iter().position(|c| c == &"1") {
            minimum = (col + 1).abs_diff(3) + row.abs_diff(3)
        }
    }

    println!("{}", minimum);
}
