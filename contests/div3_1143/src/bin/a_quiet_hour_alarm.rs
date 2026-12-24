use std::io;
/*
 * Problem: A. Quiet-Hour Alarm
 * Platform: Codeforces
 * URL: https://codeforces.com/contest/2305/problem/A
 * Time Limit: 1000 ms | Memory Limit: 256 MB
 */

fn main() {
    let mut input = io::stdin().lines().map(|l| l.unwrap());
    let t: usize = input.next().unwrap().parse().unwrap();

    for _ in 0..t {
        let line = input.next().unwrap();
        let mut nums = line.split_whitespace().map(|n| n.parse::<u32>().unwrap());

        let mut a = nums.next().unwrap();
        let d = nums.next().unwrap();
        let l = nums.next().unwrap();
        let r = nums.next().unwrap();
        let k = nums.next().unwrap();

        let quiet_hour = l..=r;

        let mut rings = 0;

        while rings != k {
            if quiet_hour.contains(&a) {
                a = r + 1;
            } else {
                rings += 1;
                a += d;
            }
        }

        println!("{}", a - d);
    }
}

/*
 * Hey, I am using zed-cph!
 * https://github.com/prtbws/zed-cph
 */
