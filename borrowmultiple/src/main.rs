fn borrow_multiple<'a>(_a: &'a i32, _b: &'a i32) -> &'a i32 {
    todo!("Return either <a> or <b>!");
}
fn main() {
    let mut a = 5;
    let mut b = 10;
    let r = borrow_multiple(&a,&b);
    dbg!(r);
    a += 5;
    b += 10;
    dbg!(a);
    dbg!(b);
}
