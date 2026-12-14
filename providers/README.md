# Soil native provider sources (relocated from canonical soil)

Relocated from `ajmwagar/soil` release `6083e6ae6fa66b3bb4bac00678f5964f7260be54`
(canonical soil must not track Rust/Cargo). These are build-only provider sources; the
canonical tree ships prebuilt `module.wasm` and sidecars. Pins: each crate's `Cargo.lock`;
`engineering-soil` still has a local `soil-lang` path dep that should be pinned to a
`soil-rust` commit. `providers/` is excluded from the workspace.
