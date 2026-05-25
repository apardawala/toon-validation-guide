# TOON Validation Guide

A non-normative, community-maintained companion to the [TOON specification](https://github.com/toon-format/spec), describing how to validate decoded TOON data against [JSON Schema 2020-12](https://json-schema.org/draft/2020-12).

---

## 1. Status & scope

- **Non-normative.** This guide is not part of the TOON specification and is not endorsed by toon-format. It tracks the spec but cannot extend it.
- **Pinned to TOON v3.x and JSON Schema 2020-12.** Every recommendation here is verified against those two versions. The matrix in §5 was produced by [runnable tests](./examples/) using `@toon-format/toon` 2.3 and the Rust `toon-format` 0.4 crate.
- **What this guide covers:** validating values *after* they have been decoded from TOON into a host language's native representation (JSON-shaped objects, arrays, scalars).
- **What it does not cover:** wire-shape validation of TOON source text (deferred — see §10), TOONish schema shorthand (deferred), languages without an official decoder (see §13).

## 2. When to use this guide

You have TOON-encoded data arriving from somewhere — an LLM response, a configuration file, an API payload — and you want schema-checked data flowing into your application. The model in this guide is:

> **Decode first. Validate second.**

Validation happens on the decoded value, not on the TOON source. Treat TOON as a serialization format; use JSON Schema for the structural and semantic contract.

## 3. The decode-then-validate model

```
  TOON source bytes
        │
        ▼
   ┌─────────┐
   │ decoder │   (e.g., @toon-format/toon, toon-format crate)
   └─────────┘
        │
        ▼
  Host value (JSON-shaped: object | array | string | number | bool | null)
        │
        ▼
   ┌────────────┐
   │ validator  │  (e.g., Ajv, jsonschema crate)
   └────────────┘
        │
        ▼
     result
```

The validator never sees TOON text. It sees the decoded value. This means:

- Any JSON Schema 2020-12 keyword that operates on shape (`type`, `properties`, `required`, `items`, `enum`, `const`, `minimum`, `pattern`, ...) works exactly as it does for JSON input.
- The TOON-specific concerns (header rows, indentation, escaping) belong to the decoder, not the schema.

**Cross-language parity — with caveats.** The same JSON Schema document yields consistent results across validators in different host languages, with three known exceptions:

1. **The integer/number distinction** (§5), where the host decoder's number typing can leak through.
2. **Regex flavor.** JSON Schema's `pattern` is nominally ECMA-262, but validators built on other regex engines (PCRE, Rust `regex`) diverge on edge cases.
3. **`format` validation.** `format` is annotation-only by default in 2020-12; validators that opt into assertion (Ajv with `ajv-formats`, etc.) implement subsets that differ. Treat `format` as advisory unless you have pinned a validator.

Everything else in the recommended keyword vocabulary (§9) behaves identically across the validators verified for v0.1.

## 4. Data-model parity with JSON

TOON's value model is a subset of JSON's:

| TOON scalar      | JSON Schema `type` |
| ---------------- | ------------------ |
| `null`           | `"null"`           |
| `true` / `false` | `"boolean"`        |
| number           | `"number"` (see §5)|
| string           | `"string"`         |
| object           | `"object"`         |
| array            | `"array"`          |

Notes:

- **Keys are always strings.** TOON has no symbolic or non-string key form.
- **No date, binary, or undefined types.** Encode dates as ISO-8601 strings (`format: "date-time"` is advisory); encode binary as base64 strings; there is no equivalent to JavaScript `undefined` — use absence or `null`.
- **Empty object and empty array** are distinct values and validate against `{"type":"object"}` and `{"type":"array"}` respectively.

## 5. The integer / number trap

TOON has **one** numeric type. JSON Schema has **two** (`integer` and `number`). When a TOON value like `42` is decoded, whether it lands in the host language as an integer or a float depends on the decoder, not on TOON.

### Empirical matrix

Measured against `count: 42` and `ratio: 3.14` from [`examples/toon/integer-vs-number.toon`](./examples/toon/integer-vs-number.toon), using `@toon-format/toon` 2.3 (Ajv 8.17 in default and strict mode) and `toon-format` 0.4 (Rust `jsonschema` 0.46):

| Schema variant                        | Ajv default       | Ajv strict             | Rust `jsonschema` |
| ------------------------------------- | ----------------- | ---------------------- | ----------------- |
| `{"type":"integer"}`                  | 42 ✓, 3.14 ✗      | 42 ✓, 3.14 ✗           | 42 ✓, 3.14 ✗      |
| `{"type":"number","multipleOf":1}`    | 42 ✓, 3.14 ✗      | 42 ✓, 3.14 ✗           | 42 ✓, 3.14 ✗      |
| `{"type":["integer","number"]}`       | 42 ✓, **3.14 ✓**  | **compile rejected**¹  | 42 ✓, **3.14 ✓**  |
| `{"type":"number"}`                   | 42 ✓, 3.14 ✓      | 42 ✓, 3.14 ✓           | 42 ✓, 3.14 ✓      |

¹ Ajv strict refuses to compile a union type without `allowUnionTypes: true` (`strictTypes` guard). Treat this as a signal, not a workaround.

### Recommendation

- **For the official TS (`@toon-format/toon`) and Rust (`toon-format`) decoders:** use `{"type":"integer"}`. It is idiomatic JSON Schema and, because both decoders preserve integer host-typing for whole-number TOON values, it produces identical accept/reject outcomes across the verified configurations.
- **For any other decoder, or when the decoder's number typing is unknown:** use `{"type":"number","multipleOf":1}`. The matrix shows identical outcomes to `type:"integer"`, with no dependency on host-typing — the validator enforces the integer constraint mathematically rather than by inspecting the host value's runtime type. This is the safer default for heterogeneous environments.

### Anti-recommendation

**Never use `{"type":["integer","number"]}`.** Two problems:

1. Lax validators silently accept `3.14`. The `number` member of the union erases the `integer` constraint.
2. Ajv strict refuses to compile it. This is the validator telling you the schema is a footgun.

If you want "accept any number," write `{"type":"number"}`. If you want "accept only integers," use one of the two recommended forms above.

## 6. Lossy-on-encode caveats

A few JavaScript / host-language values do not round-trip through TOON cleanly. The decoded value seen by your validator may not equal the value that was originally encoded:

| Original value           | After encode → decode |
| ------------------------ | --------------------- |
| `NaN`, `Infinity`        | `null`                |
| `-0`                     | `0`                   |
| BigInt outside ±2⁵³      | string                |
| JS `undefined`           | omitted (no key)      |

Implication: if your application produces TOON and you need to assert that the original values were within range, validate **before encode**, not after decode. The post-decode shape is what the validator sees; it cannot reconstruct what the encoder threw away.

## 7. Part I — Worked examples: validating decoded TOON

Each example below corresponds to a file pair under [`examples/`](./examples/) and is executed by both the TypeScript and Rust test runners on every push.

### 7a. Primitive object — baseline

TOON ([`examples/toon/user.toon`](./examples/toon/user.toon)):

```toon
name: Ada
active: true
```

Schema ([`examples/schemas/user.schema.json`](./examples/schemas/user.schema.json)):

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "type": "object",
  "properties": {
    "name":   { "type": "string", "minLength": 1 },
    "active": { "type": "boolean" }
  },
  "required": ["name", "active"],
  "additionalProperties": false
}
```

Validation outcome: ✓. Removing `active` produces a `required` violation.

### 7b. Tabular array of objects — TOON's headline feature

TOON ([`examples/toon/users-tabular.toon`](./examples/toon/users-tabular.toon)):

```toon
users[3]{id,name,role}:
  1,Ada,admin
  2,Linus,user
  3,Grace,admin
```

Schema ([`examples/schemas/users-tabular.schema.json`](./examples/schemas/users-tabular.schema.json)):

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "type": "object",
  "properties": {
    "users": {
      "type": "array",
      "items": {
        "type": "object",
        "properties": {
          "id":   { "type": "integer", "minimum": 1 },
          "name": { "type": "string", "minLength": 1 },
          "role": { "enum": ["admin", "user"] }
        },
        "required": ["id", "name", "role"],
        "additionalProperties": false
      }
    }
  },
  "required": ["users"]
}
```

The header row (`{id,name,role}`) is consumed by the decoder and never reaches the validator. The validator sees a normal array of objects. Validation outcome: ✓. A row with `role: "wizard"` fails the `enum` constraint.

### 7c. The integer/number example

TOON ([`examples/toon/integer-vs-number.toon`](./examples/toon/integer-vs-number.toon)):

```toon
count: 42
ratio: 3.14
```

Schema ([`examples/schemas/integer-vs-number.schema.json`](./examples/schemas/integer-vs-number.schema.json)) uses `$defs` to keep all four variants alongside the live constraint, so the matrix in §5 maps 1:1 to a single document. The top-level shape:

```json
{
  "properties": {
    "count": { "$ref": "#/$defs/countAsInteger" },
    "ratio": { "$ref": "#/$defs/ratioAsNumber" }
  },
  "required": ["count", "ratio"]
}
```

See §5 for the choice between `countAsInteger` and `countAsNumberMultipleOf1`.

### 7d. Nested object with optional fields

TOON ([`examples/toon/nested-optional.toon`](./examples/toon/nested-optional.toon)):

```toon
profile:
  name: Ada
  status: active
preferences:
  theme: dark
```

Schema ([`examples/schemas/nested-optional.schema.json`](./examples/schemas/nested-optional.schema.json)):

```json
{
  "$schema": "https://json-schema.org/draft/2020-12/schema",
  "type": "object",
  "properties": {
    "profile": {
      "type": "object",
      "properties": {
        "name":   { "type": "string", "minLength": 1 },
        "status": { "enum": ["active", "inactive", "pending"] },
        "bio":    { "type": "string" }
      },
      "required": ["name", "status"],
      "additionalProperties": false
    },
    "preferences": {
      "type": "object",
      "properties": {
        "theme":    { "enum": ["light", "dark", "auto"] },
        "language": { "type": "string", "pattern": "^[a-z]{2}(-[A-Z]{2})?$" }
      },
      "additionalProperties": false
    }
  },
  "required": ["profile"],
  "additionalProperties": false
}
```

Notes:

- `preferences` is optional (omitted from top-level `required`). Its absence validates; supplying it activates the inner constraints.
- `bio` is optional within `profile`. Sending `bio: null` fails (`type: "string"` does not permit null). To allow null, write `{"type": ["string","null"]}` — this is *not* the integer/number footgun, because `string` and `null` have disjoint value spaces.
- `status: "banished"` fails the `enum`.

## 8. Part II — Encoding a JSON Schema document in TOON

JSON Schema documents are themselves JSON. They can be encoded as TOON and decoded back without loss, provided you respect a few patterns. This section is included because TOON's tabular form is genuinely useful for the `properties` block of a large schema, and because the maintainer of the TOON spec called it out as worth documenting.

### Recommended patterns

- **Use tabular form for `properties`** when most fields share a similar shape (a column for `type`, one for `minimum`, etc.). Mixed-shape properties fall back to nested form.
- **Quote `$id`, `$ref`, and `$schema` URIs.** They contain `:` and `/`, which TOON otherwise treats as structural.
- **Key ordering is preserved by the decoder** for object literals in TOON. If your validator depends on `$id` appearing before `$ref` resolution (rare), the round-trip is safe.
- **`$defs` round-trips as a nested object.** No special handling required.

### What not to do

- Do not invent a TOON-native shorthand for schemas (e.g., `name: string!` for required string). That's TOONish — outside v0.1's scope (§10).
- Do not rely on TOON comments to carry semantic information. They are stripped on decode.

### Empirical verification

All four worked-example schemas from §7 (the primitive object, the tabular array, the integer-vs-number variants, and the nested optional with `pattern`) are encoded as TOON and decoded back as part of the test suite. The decoded result is asserted deep-equal against the original JSON Schema document. The tests live alongside the validation tests in [`examples/typescript/validate.test.ts`](./examples/typescript/validate.test.ts) and [`examples/rust/tests/validate.rs`](./examples/rust/tests/validate.rs) and run on every push. If a counterexample appears in the wild, please file an issue (§12) — the matrix should grow to cover it.

## 9. Recommended minimum vocabulary

The keyword subset endorsed by v0.1 of this guide, scoped to what the worked examples exercise:

**Include.** Use freely:

- Structural: `type`, `properties`, `required`, `additionalProperties`, `items`, `$ref`, `$defs`, `$id`, `$schema`
- Value constraints: `enum`, `const`, `minimum`, `maximum`, `multipleOf`, `minLength`, `maxLength`, `pattern`
- Composition: `allOf`, `anyOf`, `oneOf` (use sparingly; readability suffers fast)

**Omit from v0.1.** Not forbidden, but not endorsed without per-case evaluation:

- `format` — advisory in 2020-12; validator-dependent. Mention only when you have pinned a validator.
- `if` / `then` / `else`, `dependentSchemas` — powerful but easy to make unreadable. Prefer composing smaller schemas.
- `unevaluatedProperties`, `unevaluatedItems` — useful but interact subtly with `allOf`; defer until you need them.
- `contentEncoding`, `contentMediaType` — TOON has no binary; these add no value here.
- `prefixItems` — revisit when TOON v4 tabular form stabilizes.

Rule of thumb: **if a worked example doesn't use it, v0.1 doesn't recommend it.**

## 10. Non-goals for v0.1

These are deliberately excluded so that silence isn't read as endorsement:

- **TOONish schema shorthand** — a TOON-native syntax for writing schemas. Deferred to v0.2+ pending TOON v4 tabular-form stabilization.
- **Wire-shape validation** — schema-checking TOON source text rather than the decoded value. Currently being shaped upstream (toon-format/spec PRs #45, #46, #48); revisit once the dust settles.
- **A reference `toon-schema` library** — only useful once TOONish exists.

## 11. Resolutions of open questions

Prior discussion in `toon-format/spec` issues #7 and #17 surfaced five open questions. v0.1's answers:

1. **Naming.** This document is the "TOON Validation Guide." It is non-normative and not part of the TOON spec.
2. **Cross-language parity.** Claimed for the verified keyword subset (§9) with the exceptions in §3. The integer/number distinction (§5) is the most consequential exception and has a documented workaround.
3. **Vocabulary applicability.** §9 enumerates the supported subset. Outside the subset, the guide makes no claim.
4. **Round-tripping JSON Schema as TOON.** Yes. All four worked-example schemas survive `encode → decode` deep-equal against the original; see §8 and the round-trip tests in both example suites.
5. **Minimum useful subset.** §9.

## 12. Contributing

Issues and pull requests welcome. See [CONTRIBUTING.md](./CONTRIBUTING.md) for what to file and how to run the example tests locally. CI runs both the TypeScript and Rust example suites on every push and PR.

## 13. Versioning

This guide is pinned to TOON v3.x and JSON Schema 2020-12. See [VERSIONING.md](./VERSIONING.md) for the policy on tracking upstream changes — including the explicit statement that there is no SLA for v4 support.

## 14. Other languages

Only TypeScript and Rust have official TOON decoders today (`@toon-format/toon` and `toon-format` respectively). The decode-then-validate model applies identically in Python, Go, Java, and elsewhere: decode TOON into your host language's JSON-equivalent value, then hand it to any JSON Schema 2020-12 validator. v0.1 declines to ship example code for those languages because doing so honestly would require an official decoder; we would rather omit the example than ship a hand-rolled decoder that drifts from the spec.

If you maintain a TOON decoder in another language and would like an example added here, please open an issue.
