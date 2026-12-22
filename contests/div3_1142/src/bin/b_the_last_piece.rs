use std::io;
/*
 * Problem: B. The Last Piece
 * Platform: Codeforces
 * URL: https://codeforces.com/contest/2304/problem/B
 * Time Limit: 1000 ms | Memory Limit: 256 MB
 */

fn main() {
    let mut input = io::stdin().lines().map(|l| l.unwrap());
    let t: usize = input.next().unwrap().parse().unwrap();

    for _ in 0..t {
        let diary = input.next().unwrap();

        if diary.ends_with('L') {
            println!("-1");
        } else {
            let mut num: u64 = 1;
            for char in diary.chars().rev() {
                if char == 'L' {
                    num += 1;
                } else {
                    num = num + num + 1;
                }
            }
            println!("{}", num);
        }
    }
}

/*
 * Hey, I am using zed-cph!
 * https://github.com/prtbws/zed-cph
 */
