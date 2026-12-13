struct Dog {
    name: String,
    age: i8,
}
struct Cat {
    lives: i8,
}
trait Pet {
    fn talk(&self) -> String;
}
impl Pet for Dog {
    fn talk(&self) -> String {
        format!("Woof woof my name is {}", self.name)
    }
}
impl Pet for Cat {
    fn talk(&self) -> String {
        format!("Meow I have {} lives left!",self.lives)
    }
}
fn main() {
    let pets: Vec<Box<dyn Pet>> = vec![
        Box::new(Cat {lives: 9}),
        Box::new(Dog { name: "Bab".into(), age: 6}),
    ];
    for pet in pets {
        println!("Animal says: {}",pet.talk());
    }
}
