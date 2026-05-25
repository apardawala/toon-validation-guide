# Rust example — `jsonschema` crate

Validates decoded TOON against JSON Schema 2020-12 using the [`jsonschema`](https://crates.io/crates/jsonschema) crate and the [`toon-format`](https://crates.io/crates/toon-format) decoder.

## Run

```bash
cargo test
```

Requires Rust 1.74+ (matches `jsonschema` 0.46's MSRV).

## What it shows

```rust
use jsonschema::Validator;
use toon_format::decode_default;

let instance = decode_default(&toon_source)?;        // serde_json::Value
let validator = jsonschema::draft202012::new(&schema_json)?;
assert!(validator.is_valid(&instance));
```

Fixtures are shared with the TypeScript runner under [`../toon/`](../toon/) and [`../schemas/`](../schemas/). See the [guide](../../GUIDE.md) for the rationale behind the schema choices, especially the integer/number recommendation in §5.
