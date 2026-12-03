fn say_hello(name: String) {
    println!("Hello {name}");
}
fn main() {
    let s1 = String::from("Hello World!");
    let s2 = s1;
    dbg!(s2);
    // dbg!(s1);
    let name = "Daniel".into();
    say_hello(name);
    //say_hello(name);
}
