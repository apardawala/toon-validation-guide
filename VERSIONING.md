# Versioning

## What this guide is pinned to

- **TOON v3.x** — the current stable line of the [TOON specification](https://github.com/toon-format/spec).
- **JSON Schema 2020-12** — the [Draft 2020-12 dialect](https://json-schema.org/draft/2020-12).
- **Verified validators:**
  - TypeScript: [Ajv](https://ajv.js.org/) `^8.17.1` with `ajv-formats` `^3.0.1`, decoded by [`@toon-format/toon`](https://www.npmjs.com/package/@toon-format/toon) `^2.3.0`.
  - Rust: [`jsonschema`](https://crates.io/crates/jsonschema) `0.46`, decoded by [`toon-format`](https://crates.io/crates/toon-format) `0.4`.

If you upgrade any of those across a major version, re-run the example suites locally and check the §5 matrix in [GUIDE.md](./GUIDE.md). If results shift, file an issue.

## Guide versioning

This repository uses semantic versioning for the guide itself:

- **v0.x** — the guide is still settling. Breaking changes to recommendations may happen between minor versions if empirical evidence warrants. The §5 matrix is the most likely place for this.
- **v1.0** — declared once TOON v4 has shipped and stabilized, and the guide has tracked it (see below). Promises stability of recommendations between major versions.

## TOON version tracking — no SLA

When TOON ships a new version:

1. v0.1 of this guide intentionally makes **no promise** about when it will track v4 (or any future version). The maintainer is one person; pinning a deadline would set expectations the guide cannot keep.
2. The intent is to track upstream releases after they have **officially stabilized** (i.e., not pre-release tags). "Stabilized" in practice means the spec's `SPEC.md` and at least one official decoder have published a non-pre-release version.
3. Until tracking is complete for a new TOON version, the version pin in this file is the source of truth. If you are using TOON >3.x, parts of this guide may not apply, and you should validate that on your own before relying on the recommendations.

If you would like to accelerate tracking for a new version, the most useful contribution is a PR updating the fixtures and example suites — the prose is comparatively easy to revise once the examples reflect the new behavior.

## JSON Schema version tracking

Less of a concern. JSON Schema 2020-12 is the current stable draft; future drafts (if/when) will be evaluated when they have validator implementations across both verified ecosystems.

## How breaking changes will be announced

Via the `CHANGELOG.md` at the root of the repository (added when the first breaking change happens — premature CHANGELOG curation is exactly the kind of bloat this guide is trying to avoid).
