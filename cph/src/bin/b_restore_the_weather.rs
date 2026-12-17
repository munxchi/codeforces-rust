use std::io::{self};

/*
 * Problem: B. Restore the Weather
 * Platform: Codeforces
 * URL: https://codeforces.com/problemset/problem/1833/B
 * Time Limit: 1000 ms | Memory Limit: 256 MB
 */

fn main() {
    let mut input = io::stdin().lines().map(|l| l.unwrap());
    let t: usize = input.next().unwrap().parse().unwrap();

    for _ in 0..t {
        let _n_and_k = input.next().unwrap();

        let mut array_a: Vec<(usize, i64)> = input
            .next()
            .unwrap()
            .split_whitespace()
            .map(|x| x.parse().unwrap())
            .enumerate()
            .collect();
        array_a.sort_unstable_by_key(|a| a.1);

        let mut array_b: Vec<i64> = input
            .next()
            .unwrap()
            .split_whitespace()
            .map(|x| x.parse().unwrap())
            .collect();
        array_b.sort();

        let mut res = vec![0; array_b.len()];

        for (i, &(idx, _)) in array_a.iter().enumerate() {
            res[idx] = array_b[i];
        }

        for num in res {
            print!("{} ", num);
        }
        println!();
    }
}

/*
 * Hey, I am using zed-cph!
 * https://github.com/prtbws/zed-cph
 */
