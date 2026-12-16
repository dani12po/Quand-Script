fn main() {
    let mut s: i64 = 0;
    let mut i: i64 = 1;
    while i <= 200000 {
        s += i;
        i += 1;
    }
    println!("{}", s);
}
