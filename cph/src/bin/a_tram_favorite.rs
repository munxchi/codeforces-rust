use std::io;

/*
 * Problem: A. Tram☆Favorite
 * Platform: Codeforces
 * URL: https://codeforces.com/problemset/problem/116/A
 * Time Limit: 2000 ms | Memory Limit: 256 MB
 */

fn main() {
    let mut input = io::stdin().lines().map(|l| l.unwrap());
    let n: u16 = input.next().unwrap().parse().unwrap();

    let mut current: u64 = 0;
    let max = (0..n)
        .map(|_| {
            let line = input.next().unwrap();
            let (a, b) = line.split_once(' ').unwrap();
            let a: u64 = a.parse().unwrap();
            let b: u64 = b.parse().unwrap();
            current -= a;
            current += b;
            current
        })
        .max()
        .unwrap();

    println!("{}", max);
}

/*
 * Hey, I am using zed-cph!
 * https://github.com/prtbws/zed-cph
 */
