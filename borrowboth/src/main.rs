fn pick<'a>(c: bool, a: &'a i32, b: &'a i32) -> &'a i32 {
    if c {a} else {b}
}
fn main() {
    let a = 5;
    let b = 10;
    let r = pick(true, &a, &b);
    dbg!(r);
}
