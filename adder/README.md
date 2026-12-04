# `adder`

This crate demonstrates a small library API and tests for its behavior.

- `add` returns the sum of two `u64` values.
- `Guess::new` accepts values from 1 through 100 and panics outside that
  inclusive range.
- `greeting` currently returns `"hello!"` regardless of its `name` argument;
  the test records the current behavior.
- `Rectangle::can_hold` is private and is exercised by unit tests in the
  library module.

Run the unit tests with:

```sh
cargo test --manifest-path adder/Cargo.toml
```

Example:

```rust
use adder::{add, Guess};

assert_eq!(add(4, 2), 6);
let guess = Guess::new(42);
```
