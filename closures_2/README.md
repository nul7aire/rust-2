# Capturing values in closures

This example contrasts a closure that reads a captured value with one that
mutably borrows a vector in order to change it. Rust infers the closure's
capture behavior from what its body does.

```rust
let values = vec![1, 2, 3];
let print_values = || println!("{values:?}");
print_values();

let mut values = vec![1, 2, 3];
let mut append = || values.push(4);
append();
assert_eq!(values, vec![1, 2, 3, 4]);
```

In the existing `main.rs`, the final print after `borrows_mutably()` formats
`list`, not the mutated `lst`, so that line does not display the updated
vector. The source is left unchanged.

Run the example with:

```sh
cargo run --manifest-path closures_2/Cargo.toml
```
