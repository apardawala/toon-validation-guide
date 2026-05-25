import { readFileSync } from 'node:fs';
import { join, dirname } from 'node:path';
import { fileURLToPath } from 'node:url';

import Ajv2020 from 'ajv/dist/2020.js';
import addFormats from 'ajv-formats';
import { decode, encode } from '@toon-format/toon';
import { describe, expect, test } from 'vitest';

const __filename = fileURLToPath(import.meta.url);
const __dirname = dirname(__filename);
const fixturesDir = join(__dirname, '..');

function readToon(name: string): unknown {
  const src = readFileSync(join(fixturesDir, 'toon', name), 'utf8');
  return decode(src);
}

function readSchema(name: string): object {
  const src = readFileSync(join(fixturesDir, 'schemas', name), 'utf8');
  return JSON.parse(src);
}

// Fresh Ajv per call — schemas use $id and Ajv's per-instance cache would
// collide on re-compile. Cost is negligible at this scale.
function makeAjv(opts: { strict: boolean }) {
  const ajv = new Ajv2020({ strict: opts.strict, allErrors: true });
  addFormats(ajv);
  return ajv;
}

describe('decoded TOON validates against JSON Schema 2020-12', () => {
  test('primitive object validates', () => {
    const instance = readToon('user.toon');
    const schema = readSchema('user.schema.json');
    const validate = makeAjv({ strict: false }).compile(schema);
    expect(validate(instance), JSON.stringify(validate.errors)).toBe(true);
  });

  test('primitive object rejects missing required', () => {
    const schema = readSchema('user.schema.json');
    const validate = makeAjv({ strict: false }).compile(schema);
    expect(validate({ name: 'Ada' })).toBe(false);
  });

  test('tabular array validates', () => {
    const instance = readToon('users-tabular.toon');
    const schema = readSchema('users-tabular.schema.json');
    const validate = makeAjv({ strict: false }).compile(schema);
    expect(validate(instance), JSON.stringify(validate.errors)).toBe(true);
  });

  test('tabular array rejects unknown enum value', () => {
    const schema = readSchema('users-tabular.schema.json');
    const validate = makeAjv({ strict: false }).compile(schema);
    expect(
      validate({ users: [{ id: 1, name: 'X', role: 'wizard' }] }),
    ).toBe(false);
  });

  test('nested optional validates', () => {
    const instance = readToon('nested-optional.toon');
    const schema = readSchema('nested-optional.schema.json');
    const validate = makeAjv({ strict: false }).compile(schema);
    expect(validate(instance), JSON.stringify(validate.errors)).toBe(true);
  });

  test('nested optional rejects invalid enum', () => {
    const schema = readSchema('nested-optional.schema.json');
    const validate = makeAjv({ strict: false }).compile(schema);
    expect(
      validate({ profile: { name: 'Ada', status: 'banished' } }),
    ).toBe(false);
  });
});

// JSON Schema round-trip through TOON.
//
// The guide's §8 claims that JSON Schema documents survive encode → decode
// with no loss. This test pins that claim: we take every example schema, encode
// it as TOON, decode it back, and deep-equal against the original. If any
// schema's TOON encoding loses a key, reorders semantically-significant
// content, or mangles a URI-shaped string, this test fails.
describe('JSON Schema documents round-trip through TOON', () => {
  const schemaNames = [
    'user.schema.json',
    'users-tabular.schema.json',
    'integer-vs-number.schema.json',
    'nested-optional.schema.json',
  ];

  for (const name of schemaNames) {
    test(name, () => {
      const original = readSchema(name);
      const toon = encode(original);
      const roundTripped = decode(toon);
      expect(roundTripped).toEqual(original);
    });
  }
});

// Integer vs number empirical matrix.
//
// TOON has one numeric type. JSON Schema has two. This test records what each
// candidate schema variant does in the TS ecosystem (Ajv default + strict
// against values decoded via @toon-format/toon). The §5 recommendation in
// GUIDE.md is grounded in what this matrix actually shows.
describe('integer vs number matrix (Ajv default + strict)', () => {
  const instance = readToon('integer-vs-number.toon') as {
    count: number;
    ratio: number;
  };

  type Variant = { name: string; schema: object };
  const variants: Variant[] = [
    { name: 'type:integer', schema: { type: 'integer' } },
    { name: 'type:number+multipleOf1', schema: { type: 'number', multipleOf: 1 } },
    { name: 'type:[integer,number]', schema: { type: ['integer', 'number'] } },
    { name: 'type:number', schema: { type: 'number' } },
  ];

  for (const mode of ['default', 'strict'] as const) {
    describe(`Ajv ${mode}`, () => {
      for (const v of variants) {
        test(v.name, () => {
          const ajv = makeAjv({ strict: mode === 'strict' });
          let compileError: Error | null = null;
          let validate: ReturnType<typeof ajv.compile> | null = null;
          try {
            validate = ajv.compile(v.schema);
          } catch (e) {
            compileError = e as Error;
          }

          if (compileError) {
            // eslint-disable-next-line no-console
            console.log(
              `[Ajv ${mode}] ${v.name.padEnd(24)} COMPILE_REJECTED: ${compileError.message.split('\n')[0]}`,
            );
            // Ajv strict only rejects type:[integer,number] as a footgun — record it.
            expect(mode).toBe('strict');
            expect(v.name).toBe('type:[integer,number]');
            return;
          }

          const countOk = validate!(instance.count);
          const ratioOk = validate!(instance.ratio);
          // eslint-disable-next-line no-console
          console.log(
            `[Ajv ${mode}] ${v.name.padEnd(24)} count(42)=${countOk}  ratio(3.14)=${ratioOk}`,
          );

          // Assertions the guide should be able to make. If any flip, the
          // §5 recommendation in GUIDE.md needs re-examination.
          expect(countOk, `count=42 should satisfy ${v.name}`).toBe(true);
          if (v.name === 'type:integer' || v.name === 'type:number+multipleOf1') {
            expect(ratioOk, `ratio=3.14 should NOT satisfy ${v.name}`).toBe(false);
          } else {
            expect(ratioOk, `ratio=3.14 satisfies ${v.name} (footgun for the union, unconstrained for plain number)`).toBe(true);
          }
        });
      }
    });
  }
});
