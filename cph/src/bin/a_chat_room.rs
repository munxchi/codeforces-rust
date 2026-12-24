use std::io;
/*
 * Problem: A. Chat room
 * Platform: Codeforces
 * URL: https://codeforces.com/problemset/problem/58/A
 * Time Limit: 1000 ms | Memory Limit: 256 MB
 */

fn main() {
    let mut input = io::stdin().lines().map(|l| l.unwrap());
    let s = input.next().unwrap().trim().to_string();

    let mut res = String::new();

    for c in s.chars() {
        if res.len() == 5 {
            break;
        }

        if (c == 'h' && res.is_empty())
            || (c == 'e' && res.len() == 1)
            || (c == 'l' && (res.len() == 2 || res.len() == 3))
            || (c == 'o' && res.len() == 4)
        {
            res.push(c)
        }
    }

    if res.len() == 5 {
        println!("YES");
    } else {
        println!("NO");
    }
}

/*
 * Hey, I am using zed-cph!
 * https://github.com/prtbws/zed-cph
 */
