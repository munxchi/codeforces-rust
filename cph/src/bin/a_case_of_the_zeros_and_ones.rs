use std::io::{self, Read};

/*
 * Problem: A. Case of the Zeros and Ones
 * Platform: Codeforces
 * URL: https://codeforces.com/problemset/problem/556/A
 * Time Limit: 1000 ms | Memory Limit: 256 MB
 */

fn main() {
    let mut input = io::stdin().lines().map(|l| l.unwrap());
    let _n = input.next().unwrap();

    let mut stack: Vec<u8> = Vec::new();

    let line = input.next().unwrap();
    let str = line.as_bytes();

    for &b in str {
        if stack.is_empty() || *stack.last().unwrap() == b {
            stack.push(b);
        } else {
            stack.pop();
        }
    }

    let res = str::from_utf8(&stack).unwrap();

    println!("{}", res.len());
}

/*
 * Hey, I am using zed-cph!
 * https://github.com/prtbws/zed-cph
 */
