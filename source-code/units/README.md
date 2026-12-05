# Units

This example updates the position of a lab stage moving at constant velocity.
By default, it starts at 1 m and moves at 2 m/s for 250 ms. From this directory,
run the two calculations with the same inputs:

```bash
cargo run
```

```text
Missing ms-to-s conversion: 501.00 m
Typed quantities: 1.50 m
```

The first calculation deliberately mixes milliseconds with meters per second
using plain `f64` values. The second uses `uom` to convert the elapsed time
when it constructs a `Time`. Multiplying a `Velocity` by a `Time` then produces
a `Length`. The program extracts the result in meters when printing it.

Use `--help` to see the input units or try a longer elapsed time:

```bash
cargo run -- --help
cargo run -- --elapsed-ms 500
```

## See The Compiler Reject A Mistake

In `src/main.rs`, change `velocity * dt` to `velocity / dt` and run `cargo check`.
Dividing velocity by time produces an acceleration, so the compiler rejects the
result where the code requires a `Length`. Restore the multiplication after the
check.

The conversion at the input boundary still relies on the input unit being
correct. Labeling 250 ms with `second` instead of `millisecond` would give a
valid `Time` of 250 s and a wrong position of 501 m.
