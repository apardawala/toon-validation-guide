# Contributing

Thanks for your interest. This guide is small on purpose; contributions that keep it small are welcomed warmly.

## What to file

- **Bug reports** against the worked examples (a test that fails on a supported platform, an outdated dependency, a schema that no longer validates what the prose claims).
- **Counterexamples** to anything in [GUIDE.md](./GUIDE.md) — particularly the cross-language parity claims in §3 and the integer/number matrix in §5. Empirical pushback is the most valuable kind.
- **Decoder additions** for languages with an official TOON decoder. If a new official decoder appears (Python, Go, etc.), a parallel `examples/<lang>/` directory mirroring the existing TS and Rust runners is welcome.
- **Spec updates.** When TOON or JSON Schema bumps a version, the guide needs to track it. See [VERSIONING.md](./VERSIONING.md).

## What not to file

- **Schema design opinions** for downstream applications. This guide describes how to validate; it does not prescribe what your schemas should say.
- **Feature requests for TOONish schema shorthand.** That work is deferred to v0.2+ (see GUIDE §10) and tracked upstream.
- **Requests to make the guide normative.** It is non-normative by design. The TOON spec is the authority for serialization; this guide is a community companion.

## Running the example tests

Both example suites share the same TOON and JSON Schema fixtures under [`examples/toon/`](./examples/toon/) and [`examples/schemas/`](./examples/schemas/). Changes to fixtures must keep both suites green.

```bash
# TypeScript (requires Node 20+)
cd examples/typescript
npm install
npm test

# Rust (requires Rust 1.74+ for jsonschema 0.46)
cd examples/rust
cargo test
```

CI runs both on every push and PR; see [`.github/workflows/ci.yml`](./.github/workflows/ci.yml).

## Pull requests

- **One concern per PR.** Mixing fixture changes with prose changes makes review harder.
- **Update the matrix if you touch §5.** The integer/number matrix is the load-bearing claim of the guide. If the underlying tests change, the table in GUIDE.md must change in the same PR.
- **Keep the prose terse.** Reference, not tutorial.

## License

By contributing, you agree that your contributions will be licensed under the [MIT License](./LICENSE).
