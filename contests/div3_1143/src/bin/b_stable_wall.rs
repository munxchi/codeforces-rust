use std::io;
/*
 * Problem: B. Stable Wall
 * Platform: Codeforces
 * URL: https://codeforces.com/contest/2305/problem/B
 * Time Limit: 1000 ms | Memory Limit: 256 MB
 */

fn main() {
    let mut input = io::stdin().lines().map(|l| l.unwrap());
    let t: usize = input.next().unwrap().parse().unwrap();

    'outer: for _ in 0..t {
        let first = input.next().unwrap();
        let (n, m) = first.split_once(' ').unwrap();
        let n: u64 = n.parse().unwrap();
        let _m: u64 = m.parse().unwrap();

        let mut lines: Vec<_> = (0..n).map(|_| input.next().unwrap()).collect();
        lines.sort_unstable_by_key(|l| l.bytes().filter(|&c| c == b'#').count());

        let grid: Vec<&[u8]> = lines.iter().map(|l| l.as_bytes()).collect();

        for (i, layer) in grid.iter().enumerate().take(grid.len() - 1) {
            for (j, &b) in layer.iter().enumerate() {
                if b == b'#' && grid[i + 1][j] != b'#' {
                    println!("NO");
                    continue 'outer;
                }
            }
        }

        println!("YES");
    }
}

/*
 * Hey, I am using zed-cph!
 * https://github.com/prtbws/zed-cph
 */
