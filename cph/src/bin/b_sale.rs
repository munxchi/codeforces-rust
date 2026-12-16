use std::io::{self, Read};

/*
 * Problem: B. Sale
 * Platform: Codeforces
 * URL: https://codeforces.com/problemset/problem/34/B
 * Time Limit: 2000 ms | Memory Limit: 256 MB
 */

fn main() {
    let mut input = io::stdin().lines().map(|l| l.unwrap());

    let line = input.next().unwrap();
    let (_n, m) = line.split_once(' ').unwrap();

    let m: u8 = m.parse().unwrap();

    let mut tvs: Vec<i16> = input
        .next()
        .unwrap()
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();
    tvs.sort_unstable();

    let sum: u64 = tvs
        .iter()
        .filter(|&&tv| tv < 0)
        .map(|tv| u64::from(tv.unsigned_abs()))
        .take(m as usize)
        .sum();

    println!("{}", sum);
}

/*
 * Hey, I am using zed-cph!
 * https://github.com/prtbws/zed-cph
 */
