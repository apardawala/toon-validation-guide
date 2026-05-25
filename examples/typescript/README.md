# TypeScript example — Ajv

Validates decoded TOON against JSON Schema 2020-12 using [Ajv 8](https://ajv.js.org/) and [`@toon-format/toon`](https://www.npmjs.com/package/@toon-format/toon).

## Run

```bash
npm install
npm test
```

Requires Node 20+.

## What it shows

```ts
import Ajv2020 from 'ajv/dist/2020.js';
import addFormats from 'ajv-formats';
import { decode } from '@toon-format/toon';

const ajv = new Ajv2020({ strict: false, allErrors: true });
addFormats(ajv);

const instance = decode(toonSource);          // host value
const validate = ajv.compile(jsonSchema);     // JSON Schema 2020-12
if (!validate(instance)) console.error(validate.errors);
```

Fixtures are shared with the Rust runner under [`../toon/`](../toon/) and [`../schemas/`](../schemas/). See the [guide](../../GUIDE.md) for the rationale behind the schema choices, especially the integer/number recommendation in §5.
