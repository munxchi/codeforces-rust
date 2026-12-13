use std::io::{self, Read};

/*
 * Problem: A. Twins
 * Platform: Codeforces
 * URL: https://codeforces.com/problemset/problem/160/A
 * Time Limit: 2000 ms | Memory Limit: 256 MB
 */

fn main() {
    let mut lines = io::stdin().lines().map(|l| l.unwrap());
    let _n = lines.next().unwrap();

    let mut coins: Vec<u16> = lines
        .next()
        .unwrap()
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();
    coins.sort();

    let sum: u16 = coins.iter().sum();
    let half_sum = sum / 2;

    let mut running_sum = 0;
    let mut minimum = 0;
    for coin in coins.iter().rev() {
        if running_sum > half_sum {
            break;
        }
        running_sum += coin;
        minimum += 1;
    }

    println!("{}", minimum);
}

/*
 * Hey, I am using zed-cph!
 * https://github.com/prtbws/zed-cph
 */
