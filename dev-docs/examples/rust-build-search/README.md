# Rust Build and Search Example

This example shows how to:

1. Build a tiny in-memory inverted index from sample documents.
2. Search it with one or more query terms.

## Run it

```bash
cd dev-docs/examples/rust-build-search
cargo build
cargo run -- rust search
```

## Expected output

```text
Matches for query: "rust search"
1. This example shows how to build and search an index in Rust.
```

## Notes

- Query matching is case-insensitive.
- Multi-word queries use AND semantics (all terms must be present).
