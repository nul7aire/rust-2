# Closure fallback

This example gives a shirt based on an optional user preference. The closure
passed to `Option::unwrap_or_else` calculates the store's most-stocked color
only when the preference is `None`.

For example:

```rust
let default = || 42;
let chosen = Some(7).unwrap_or_else(default);
assert_eq!(chosen, 7);
```

If the option is `None`, the closure is called and supplies the fallback value.
Run the inventory example with:

```sh
cargo run --manifest-path closures/Cargo.toml
```
