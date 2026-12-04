// box is a smart ptrs..allows to store data on the heap
// - they don't have performance overhead
//
// - use when a type whose size can't be known at compile time, but have to use value of that type
// in a context that requires an exact size
//
// - When you have a large amount of data, and you want to transfer ownership but ensure that the data won’t be copied when you do so
//
// - When you want to own a value, and you care only that it’s a type that implements a particular
// trait rather than being of a specific type
//
enum List {
    Cons(i32, Box<List>),
    Nil,
}

use crate::List::{Cons, Nil};

fn main() {
    let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
}
