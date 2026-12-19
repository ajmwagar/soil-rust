# soil-wasm

Temporary WASI p2 runner for the Soil bootstrap interpreter.

Wasmtime links WASI. This bootstrap runner maps dynamic Soil `host-call`
names to `wasi:cli`, `wasi:io` and the WIT capability contracts used by the
tests, including `soil:digest` (`blake3` returns the canonical
`blake3:<64 hex>` content id; `sha256` is legacy Spore-lock compatibility).
The self-hosted compiler emits the WIT imports directly.

```sh
cargo build -p soil-wasm --target wasm32-wasip2 --release

wasmtime run --dir . target/wasm32-wasip2/release/soil-wasm.wasm \
  --prelude core/prelude.soil \
  --call main \
  std/bindings/wasi-io.generated.soil \
  std/bindings/wasi-cli.generated.soil \
  core/repl.soil \
  tools/repl/main.soil
```
