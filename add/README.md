# `add` workspace

This directory is a small Cargo workspace with two members:

- `add_one` is a library crate that exposes `add` and `add_one`.
- `adder` is a binary crate that depends on `add_one` and calls `add_one` from
  `main`.

Run the binary from the workspace root with:

```sh
cargo run --manifest-path add/Cargo.toml -p adder
```

Run the workspace tests with:

```sh
cargo test --manifest-path add/Cargo.toml --workspace
```

The library functions can also be used from Rust code:

```rust
assert_eq!(add_one::add(2, 3), 5);
assert_eq!(add_one::add_one(10), 11);
```
