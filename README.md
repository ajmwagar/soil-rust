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

## Native byte digest

`soil-lang` exposes one host-free byte digest builtin:

```soil
(sha256-bytes "abc")              ; => "ba7816bf..."
(sha256-bytes (list 97 98 99))    ; same bytes, same digest
```

It returns lowercase SHA-256 hex over the UTF-8 bytes of a string or an explicit
byte list. It is a pure computation, not a capability: no grant, host call,
clock, network, or process is involved. Packages that must also run on an older
bootstrap image keep a portable pure-Soil fallback and probe this builtin with
`try-eval`; the digest spelling and lock identity stay SHA-256.

## Releases

Tagged builds (`v*`) produce `soil-c` and `soil-run` archives for Linux x86-64,
macOS arm64, and macOS x86-64. The saved bootstrap seed from the monorepo
transition:

```text
sha256 3f58bee9e33aecf79991a2e2bdfa1f81926d625aec9825d56427dacb857f53b5
source 96333190cc5e6105cf382406e0b3b79f63879c37
```

The hash is recorded in `bootstrap/seed.txt`; binaries are not committed.
