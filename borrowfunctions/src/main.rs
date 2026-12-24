fn borrows(x: &i32) {
    dbg!(x);
}
fn main() {
    let mut val = 32;
    borrows(&val);
    val += 5;
    dbg!(val);
}
