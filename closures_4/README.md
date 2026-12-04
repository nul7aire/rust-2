# Caching a closure result

`Cacher<T>` stores a closure with the signature `Fn(u32) -> u32` and remembers
its first calculated value. In `main`, two calls with `10` demonstrate that the
calculation runs once.

The current implementation stores only one value and does not remember which
argument produced it. A later call with a different argument would also return
the first cached result; this example is not a general-purpose cache.

Run it with:

```sh
cargo run --manifest-path closures_4/Cargo.toml
```
