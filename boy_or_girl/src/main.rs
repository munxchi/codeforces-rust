use std::{collections::HashSet, io};

fn main() {
    let mut buf = String::new();
    io::stdin().read_line(&mut buf).unwrap();

    if buf
        .trim()
        .chars()
        .collect::<HashSet<char>>()
        .len()
        .is_multiple_of(2)
    {
        println!("CHAT WITH HER!");
    } else {
        println!("IGNORE HIM!")
    }
}
