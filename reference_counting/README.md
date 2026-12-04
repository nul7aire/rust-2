# Shared ownership with `Rc<T>`

The list uses `Rc<List>` so several list nodes can own a reference to the same
tail. `Rc::clone` creates another shared owner; it does not deep-copy the list.
`Rc::strong_count` reports the number of live strong owners.

In `main`, `b` and the scoped `c` each share `a`'s list. When `c` leaves its
scope, its strong reference is dropped and the count decreases. `Rc` is for
single-threaded shared ownership; it does not provide thread-safe sharing.

Run the example with:

```sh
cargo run --manifest-path reference_counting/Cargo.toml
```
