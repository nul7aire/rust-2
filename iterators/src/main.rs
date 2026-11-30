// the iterator pattern allows to perform some task on a sequence of items in turn.

fn main() {
    let v1: Vec<i32> = vec![1, 2, 3];

    let v1_iter = v1.iter();

    for val in v1_iter {
        println!("Got: {val}");
    }

    // methods that produce other iterators
    let v2: Vec<_> = v1.iter().map(|x| x + 1).collect(); // the map method returns a new modified iterator
}
