fn identity(x: &i32) -> &i32 {
    x
}
fn main() {
    let mut val = 40;
    let out = identity(&val);
    dbg!(out);
}
