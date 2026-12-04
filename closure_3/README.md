# Closure capture and call traits

The example shows closures capturing names and vectors from their surrounding
scope, including a `move` closure that takes ownership of its captured value.
It also demonstrates a generic function accepting an `FnOnce` closure:

```rust
fn execute<F>(action: F) -> String
where
    F: FnOnce() -> String,
{
    action()
}

let message = execute(|| String::from("Hello Rust!"));
assert_eq!(message, "Hello Rust!");
```

`FnOnce` is the least restrictive call trait: the closure can be called once
and may consume captured values. `FnMut` closures may mutate captured state,
while `Fn` closures only need shared access.

Run the example with:

```sh
cargo run --manifest-path closure_3/Cargo.toml
```
