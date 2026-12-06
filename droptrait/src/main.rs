struct Droppable {
    name: &'static str,
}
impl Drop for Droppable {
    fn drop(&mut self) {
        println!("Dropping {}", self.name);
    }
}
fn main() {
    let a = Droppable {name: "a"};
    {
        let b = Droppable { name: "b"};
        {
            let c = Droppable {name: "c"};
            let d = Droppable {name: "d"};
            println!("Innermost block!");
        }
        println!("Nested block!");
    }
    drop(a);
    println!("Outermost block!");
}
