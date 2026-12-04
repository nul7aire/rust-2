# The `Drop` trait

`CustomSmartPointer` implements `Drop`, so its `drop` method runs when an
instance goes out of scope. Local variables are dropped in reverse order of
creation. The call to `drop(_c)` explicitly ends `_c`'s lifetime early; Rust
does not allow calling the `Drop::drop` method directly.

Run the example with:

```sh
cargo run --manifest-path drop_traits/Cargo.toml
```
