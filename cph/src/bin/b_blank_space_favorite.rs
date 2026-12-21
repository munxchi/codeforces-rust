use std::io;
/*
 * Problem: B. Blank Space☆Favorite
 * Platform: Codeforces
 * URL: https://codeforces.com/problemset/problem/1829/B
 * Time Limit: 1000 ms | Memory Limit: 256 MB
 */

fn main() {
    let mut input = io::stdin().lines().map(|l| l.unwrap());
    let t: usize = input.next().unwrap().parse().unwrap();

    for _ in 0..t {
        let len = input.next().unwrap();
        let line = input.next().unwrap();
        let nums = line.split_whitespace();

        let mut longest = 0;
        let mut current = 0;

        let mut in_streak = false;
        for num in nums {
            if in_streak {
                if num == "0" {
                    current += 1;
                    longest = longest.max(current);
                } else {
                    current = 0;
                    in_streak = false;
                }
            } else if num == "0" {
                current = 1;
                longest = longest.max(current);
                in_streak = true;
            }
        }

        println!("{}", longest);
    }
}

/*
 * Hey, I am using zed-cph!
 * https://github.com/prtbws/zed-cph
 */
