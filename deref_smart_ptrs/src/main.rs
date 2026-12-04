use std::ops::Deref;

// Returning a reference to the inner value enables `*` and deref coercions.
impl<T> Deref for MyBox<T> {
    type Target = T;
    //
    // idiomatic
    // fn deref(&self) -> &Self::Target {
    //     &self.0
    // }
    fn deref(&self) -> &T {
        &self.0
    }
}

struct MyBox<T>(T);

impl<T> MyBox<T> {
    fn new(x: T) -> Self {
        Self(x)
    }
}

fn helo(name: &str) {
    println!("Hello, {name}!");
}

fn main() {
    let x = 5;
    let y = MyBox::new(x);

    assert_eq!(5, x);
    assert_eq!(5, *y);

    let m = MyBox::new(String::from("Rust lang is good"));
    helo(&m);
}
