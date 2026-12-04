# Iterators

`main.rs` iterates over a vector by shared reference, then maps each item to a
new value. Iterator adapters such as `map` are lazy: they describe work that
will happen when a consumer such as `collect` requests the items.

```rust
let values = vec![1, 2, 3];
let incremented: Vec<_> = values.iter().map(|value| value + 1).collect();
assert_eq!(incremented, vec![2, 3, 4]);
```

`lib.rs` adds examples of manually calling `next`, consuming an iterator with
`sum`, and using `filter` to keep shoes of a requested size. The latter uses
`into_iter`, so it consumes the input vector and returns ownership of the
matching shoes.

Run the binary or tests with:

```sh
cargo run --manifest-path iterators/Cargo.toml
cargo test --manifest-path iterators/Cargo.toml
```
