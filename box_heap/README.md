# `Box<T>` and recursive data

`Box<T>` owns a value stored on the heap and provides indirection to it. This
example uses that indirection in `List`: without it, the size of `Cons` would
depend recursively on the size of another `List`.

The list built in `main` represents `1 -> 2 -> 3 -> Nil`. A small standalone
example of heap allocation is:

```rust
let value = Box::new(5);
assert_eq!(*value, 5);
```

Heap allocation and pointer indirection have costs; `Box` is useful when
ownership, indirection, or a compile-time-known representation is needed, not
as a free performance optimization.

Run the example with:

```sh
cargo run --manifest-path box_heap/Cargo.toml
```
