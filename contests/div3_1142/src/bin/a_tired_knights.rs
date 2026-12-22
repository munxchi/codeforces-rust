use std::io;
/*
 * Problem: A. Tired Knights
 * Platform: Codeforces
 * URL: https://codeforces.com/contest/2304/problem/A
 * Time Limit: 1000 ms | Memory Limit: 256 MB
 */

fn main() {
    let mut input = io::stdin().lines().map(|l| l.unwrap());
    let t: usize = input.next().unwrap().parse().unwrap();

    for _ in 0..t {
        input.next().unwrap();

        let nums: Vec<u64> = input
            .next()
            .unwrap()
            .split_whitespace()
            .map(|x| x.parse().unwrap())
            .collect();

        let max: u64 = *nums.iter().max().unwrap();
        if nums[0] == max || nums[nums.len() - 1] == max {
            println!("{}", max - 1);
        } else {
            println!("{}", max - 2);
        }
    }
}

/*
 * Hey, I am using zed-cph!
 * https://github.com/prtbws/zed-cph
 */
