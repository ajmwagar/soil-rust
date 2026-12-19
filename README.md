# soil-rust

Rust bootstrap compiler and interpreter for [Soil](https://github.com/ajmwagar/soil).

This repository exists only to bootstrap the Soil-written compiler. It is not the
runtime, not Loam, and not the final compiler.

It contains:

- the S-expression reader
- the interpreter
- the numeric core
- the Rust Wasm backend
- `soil-c`, which emits Wasm from numeric-core Soil
- `soil-run`, which runs Soil files on the bootstrap interpreter
- the language prelude

## Build

```sh
cargo build -p soil-lang --bin soil-c --bin soil-run
```

## Run the Soil compiler

```sh
# from a checkout that has ajmwagar/soil next to ajmwagar/soil-rust
SOURCE="$(cat ../soil/tests/runtime-smoke.soil)"

cargo run -q -p soil-lang --bin soil-run -- \
  --prelude crates/soil-lang/stdlib/prelude.soil \
  --call main \
  ../soil/compiler/core.soil ../soil/compiler/main.soil \
  --arg "$SOURCE" > /tmp/runtime-bytes.txt

python3 ../soil/scripts/bytes-to-wasm.py /tmp/runtime-bytes.txt /tmp/runtime.wasm
wasmtime run --invoke rt/test-cons /tmp/runtime.wasm
# 1
```

## Digests are host capabilities

There is no host-free digest builtin in the language. A Soil program calls the
`soil:digest@0.1.0` WIT contract through its generated binding; the host
computes the bytes in native code. BLAKE3 is the canonical content id
(`blake3:<64 hex>`) and matches the VFS content id.

The bootstrap `soil-wasm` runner maps those `host-call` names to the same WIT
contract so tests can run before the self-hosted compiler emits direct imports.
The self-hosted/compiled compiler imports the WIT interface, not a Rust
interpreter builtin.

## Releases

Tagged builds (`v*`) produce `soil-c` and `soil-run` archives for Linux x86-64,
macOS arm64, and macOS x86-64. The saved bootstrap seed from the monorepo
transition:

```text
sha256 3f58bee9e33aecf79991a2e2bdfa1f81926d625aec9825d56427dacb857f53b5
source 96333190cc5e6105cf382406e0b3b79f63879c37
```

The hash is recorded in `bootstrap/seed.txt`; binaries are not committed.
