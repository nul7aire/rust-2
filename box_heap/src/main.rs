// `Box<T>` owns a value stored on the heap and provides pointer indirection.
// The allocation and indirection have costs; use `Box` when its ownership or
// indirection is useful, not as a zero-cost optimization.
//
// - Use it to give a recursive type a finite, known size.
//
// - Use it to transfer ownership of data without copying the data itself.
//
// - Use it for an owned trait object when the concrete type can vary.
//
// The indirection here makes each recursive `Cons` node a finite size.
enum List {
    Cons(i32, Box<List>),
    Nil,
}

use crate::List::{Cons, Nil};

fn main() {
    let list = Cons(1, Box::new(Cons(2, Box::new(Cons(3, Box::new(Nil))))));
}
