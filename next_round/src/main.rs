use std::io;

fn main() {
    let mut buf = String::new();
    io::stdin().read_line(&mut buf).unwrap();

    let (n, k) = buf.trim().split_once(' ').unwrap();
    let n: usize = n.parse().unwrap();
    let k: usize = k.parse().unwrap();

    buf.clear();
    io::stdin().read_line(&mut buf).unwrap();

    let nums: Vec<u8> = buf.split_whitespace().map(|x| x.parse().unwrap()).collect();

    let kth = nums[k - 1];

    println!("{}", nums.iter().filter(|&&x| x > 0 && x >= kth).count());
}
