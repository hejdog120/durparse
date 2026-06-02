# durparse

A small Rust command line tool for turning human duration strings into seconds. It started as a helper for reading retry windows in webhook payloads, where values arrive as things like `1h30m` or `2d4h`.

## What it handles

- Compound values: `1h30m`, `2d4h15m`, `45s`
- Repeated units: `10m5m` adds up to `15m`
- Spaces between components: `1h 30m`
- Integer values only; decimals and negative numbers are rejected
- Unknown units return a clear error instead of guessing

## Usage

```sh
cargo run -- 1h30m --to sec
# 5400 sec
```

Convert to another whole unit:

```sh
cargo run -- 2d4h --to hour
# 52 hour
```

The `--to` flag accepts `sec`, `min`, `hour`, and `day`. Partial units are truncated, so `90s --to min` prints `1 min`.

## Edge cases

- Empty input exits with status `2`.
- A number without a unit, such as `30`, is an error.
- Overflow is checked while multiplying and adding each component.
- Whitespace between a number and its unit is not accepted; write `30m`, not `30 m`.

## Tests

```sh
cargo test
```

The parser lives in `src/lib.rs`; the command line wrapper in `src/main.rs` only handles arguments and exit codes.
