use std::io;
/*
 * Problem: A. Orac and Factors
 * Platform: Codeforces
 * URL: https://codeforces.com/problemset/problem/1350/A
 * Time Limit: 2000 ms | Memory Limit: 256 MB
 */

fn main() {
    let mut input = io::stdin().lines().map(|l| l.unwrap());
    let t: usize = input.next().unwrap().parse().unwrap();

    for _ in 0..t {
        let line = input.next().unwrap();
        let (n, k) = line.split_once(' ').unwrap();
        let mut n: u64 = n.parse().unwrap();
        let mut k: u64 = k.parse().unwrap();

        while k > 0 {
            if n.is_multiple_of(2) {
                n += k * 2;
                break;
            }
            let f = (2..=n).find(|&x| n.is_multiple_of(x)).unwrap();
            n += f;
            k -= 1;
        }
        println!("{}", n);
    }
}

/*
 * Hey, I am using zed-cph!
 * https://github.com/prtbws/zed-cph
 */
