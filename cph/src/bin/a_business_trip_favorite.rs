use std::io;

/*
 * Problem: A. Business trip☆Favorite
 * Platform: Codeforces
 * URL: https://codeforces.com/problemset/problem/149/A
 * Time Limit: 2000 ms | Memory Limit: 256 MB
 */

fn main() {
    let mut input = io::stdin().lines().map(|l| l.unwrap());

    let k: u8 = input.next().unwrap().parse().unwrap();

    let mut months: Vec<u8> = input
        .next()
        .unwrap()
        .split_whitespace()
        .map(|x| x.parse().unwrap())
        .collect();
    months.sort();

    if k == 0 {
        println!("0");
    } else {
        let mut min = 0;
        let mut sum = 0;
        for num in months.iter().rev() {
            sum += num;
            min += 1;
            if sum >= k {
                break;
            }
        }

        if sum < k {
            println!("-1");
        } else {
            println!("{}", min);
        }
    }
}

/*
 * Hey, I am using zed-cph!
 * https://github.com/prtbws/zed-cph
 */
