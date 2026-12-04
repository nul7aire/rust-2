# Dereferencing and coercion

`MyBox<T>` is a minimal tuple wrapper. Its `Deref` implementation returns a
reference to the wrapped value, which makes `*y` work and allows deref coercion
at function calls.

In `helo(&m)`, `m` is a `MyBox<String>`. Rust dereferences it as needed to pass
the string as `&str`. This coercion does not move the wrapped string.

Run the example with:

```sh
cargo run --manifest-path deref_smart_ptrs/Cargo.toml
```
