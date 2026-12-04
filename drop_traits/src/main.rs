struct CustomSmartPointer {
    data: String,
}

impl Drop for CustomSmartPointer {
    fn drop(&mut self) {
        println!("Dropping CustomSmartPointer with data: `{}`!", self.data);
    }
}

fn main() {
    let _c = CustomSmartPointer {
        data: String::from("my stuff"),
    };
    let _d = CustomSmartPointer {
        data: String::from("other stuff"),
    };

    // variables are dropped in reverse order of their creation.

    println!("CustomSmartPointers created.");

    // to foce drop an instance; by-pass automatic drop after the end of the scope
    drop(_c);

    println!("CustomSmartPointer dropped before the end of main.");
}
