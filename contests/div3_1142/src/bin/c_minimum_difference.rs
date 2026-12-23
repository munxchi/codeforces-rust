use std::io;
/*
 * Problem: C. Minimum Difference
 * Platform: Codeforces
 * URL: https://codeforces.com/contest/2304/problem/C
 * Time Limit: 1000 ms | Memory Limit: 256 MB
 */

fn main() {
    let mut input = io::stdin().lines().map(|l| l.unwrap());
    let t: usize = input.next().unwrap().parse().unwrap();

    for _ in 0..t {
        let line = input.next().unwrap();
        let (n, s) = line.split_once(' ').unwrap();

        let n: usize = n.parse().unwrap();
        let s: u64 = s.parse().unwrap();

        let mut res: Vec<_> = (1..=n as u64).collect();

        let sum = res.iter().sum::<u64>();
        if sum > s {
            println!("-1");
        } else {
            let diff = s - sum;
            let slide_by = diff / n as u64;
            for num in res.iter_mut() {
                *num += slide_by;
            }

            let sum = res.iter().sum::<u64>();
            let new_diff = s - sum;
            for num in res.iter_mut().rev().take(new_diff as usize) {
                *num += 1;
            }
            for num in res {
                print!("{} ", num);
            }
            println!()
        }
    }
}

/*
 * Hey, I am using zed-cph!
 * https://github.com/prtbws/zed-cph
 */
