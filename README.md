# Addition Calculator

A small Rust command-line calculator that does one thing: adds two integers.

## Run it

Pass exactly two signed 64-bit integers:

```sh
cargo run -- 12 30
```

The result is printed to standard output:

```text
42
```

Invalid input, the wrong number of arguments, and integer overflow produce an error and a non-zero exit code.

## Test it

```sh
cargo test
```
