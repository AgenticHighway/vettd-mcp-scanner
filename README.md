# mcp-scanner

MCP scanner adapter template.

**This is a starter template — the scanning engine is a stub.** The external
integration surface (types, HTTP connector) is intact and meant to be reused
as-is; replace `scan_asset` in `crates/mcp-scanner/src/scanner.rs` with your
own implementation.

This crate performs no filesystem I/O, no network access, and no stdout/stderr
output — all inputs are pre-loaded by the caller. That boundary is intentional:
the scanner is designed to be embedded by any consumer (CLI, service, WASM
module) without modification.

**Status:** private repo, licensed under Apache License 2.0 (see
[LICENSE](LICENSE)).

## Contents

| Path | What it is |
|---|---|
| `crates/mcp-scanner/` | the scanner engine (stub) — see [`lib.rs`](crates/mcp-scanner/src/lib.rs) for the entry point and contract |
| `crates/mcp-http-shim/` | localhost HTTP sidecar exposing the scanner — `GET /health` + `POST /scan` on `127.0.0.1` (`VETTD_SHIM_PORT`, default 8788); response carries findings, structural flags, and the scanner version |

## Build & test

```sh
cargo fmt --check
cargo clippy --all-targets -- -D warnings
cargo test
```
