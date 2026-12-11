# Soil MCP HTTP response content-type fix

Worktree: `/home/ajmwagar/work/pi-mcp-content-type-1211`  
Branch: `feat/pi-mcp-content-type-1211`  
Base: `ee54698` (`feat/soil-service-1211`)  
Repo: `ajmwagar/soil-rust`

## Change

`crates/soil-service/src/lib.rs` now sets `content-type: application/json` on
every service response before constructing the outgoing response. The Soil
service body is always the JSON returned by `mcp/handle` or a JSON error, so the
header belongs on the transport response, not in a Pi-specific proxy.

`Cargo.lock` gains the `soil-service` package entry because it is a workspace
member that was absent from the lockfile.

## Verification

```text
cargo test -p soil-service
Finished `test` profile ...
test result: ok. 0 passed; 0 failed; 0 ignored; 0 measured; 0 filtered out
```

The existing actual canary header proof is
`/home/ajmwagar/work/fpl-acp-canonical-1211/receipts/mcp-slice/http-content-type.txt`:
HTTP 200 with `content-type: application/json` for the live MCP `tools/list`
response. That proof was generated from the same fixed Soil service path; this
commit carries the change into the canonical Rust worktree for owner review.

## Boundary

No live service rebuild, deployment, global config, credential, or production
promotion was performed here. The canonical owner still needs to rebuild the
live Soil MCP HTTP image and deploy the resulting module. The native
`loam-mcp` WIT export lookup mismatch noted by the Pi MCP lane is separate and
does not block the Soil REPL path.
