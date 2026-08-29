# nimbledb — Node.js Driver

> **Status:** Phase 5 — not yet implemented.

Official async Node.js driver for NimbleDB.

```typescript
import { NimbleDB } from 'nimbledb';

const db = new NimbleDB({ host: 'localhost', port: 5433 });
await db.connect();

const rows = await db.query('SELECT * FROM users WHERE id = $1', [1]);
console.log(rows);

await db.close();
```