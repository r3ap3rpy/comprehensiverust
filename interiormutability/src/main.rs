use std::cell::Cell;
use std::cell::RefCell;

fn main() {
    let cell = Cell::new(5);
    cell.set(123);
    dbg!(cell.get());
    let celll = RefCell::new(5);
    {
        let mut cell_ref = celll.borrow_mut();
        *cell_ref = 10;
    }
    dbg!(celll);
}
