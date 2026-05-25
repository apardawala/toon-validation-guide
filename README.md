# TOON Validation Guide

A community-maintained companion to the [TOON specification](https://github.com/toon-format/spec) describing how to validate decoded TOON data against [JSON Schema 2020-12](https://json-schema.org/draft/2020-12).

**Non-normative.** This is not part of the TOON spec and is not endorsed by toon-format. It tracks the spec but cannot extend it.

- **Read the guide:** [GUIDE.md](./GUIDE.md)
- **Runnable examples:** [`examples/typescript/`](./examples/typescript/), [`examples/rust/`](./examples/rust/)
- **Versioning:** pinned to TOON v3.x and JSON Schema 2020-12 — see [VERSIONING.md](./VERSIONING.md)
- **Contributing:** [CONTRIBUTING.md](./CONTRIBUTING.md)

## What this gets you

A short, reference-shaped doc and two runnable example suites (TypeScript via Ajv, Rust via the `jsonschema` crate) that show how to:

1. Decode TOON into a host-language value.
2. Validate that value against a JSON Schema 2020-12 document.
3. Avoid the integer/number portability footgun ([§5](./GUIDE.md#5-the-integer--number-trap)) — the one place where the same schema can produce different results across host languages, with a documented workaround.

## License

MIT. See [LICENSE](./LICENSE).
