fn say_my_name(name: String) {
    println!("What is my name: {name} ?");
}
fn main() {
    let name: String = "Walter".into();
    say_my_name(name.clone());
    say_my_name(name);
}
