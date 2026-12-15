use std::io::{self, Read};

/*
 * Problem: A. Gravity Flip
 * Platform: Codeforces
 * URL: https://codeforces.com/problemset/problem/405/A
 * Time Limit: 1000 ms | Memory Limit: 256 MB
 */

fn main() {
    let mut lines = io::stdin().lines().map(|l| l.unwrap());
    let _n = lines.next().unwrap();

    let mut columns: Vec<u16> = lines
        .next()
        .unwrap()
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();
    columns.sort();

    for column in columns {
        print!("{} ", column);
    }
}

/*
 * Hey, I am using zed-cph!
 * https://github.com/prtbws/zed-cph
 */
