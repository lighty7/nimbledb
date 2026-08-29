# NimbleDB Roadmap

## Phase 1 — Core Engine + Basic SQL
**Goal:** A working database that can store and query tables from disk.

- [ ] Page layout (4KB fixed-size pages)
- [ ] DiskManager (read/write pages)
- [ ] BufferPool with LRU eviction
- [ ] B-Tree index (insert, search, range scan, delete)
- [ ] Table heap (insert tuple, scan, delete by RecordId)
- [ ] Catalog (schema persistence)
- [ ] SQL: CREATE TABLE, DROP TABLE
- [ ] SQL: INSERT INTO
- [ ] SQL: SELECT with WHERE (basic predicates)
- [ ] SQL: CREATE INDEX, DROP INDEX
- [ ] Test suite for all of the above

## Phase 2 — JOINs + Aggregations
- [ ] INNER JOIN, LEFT JOIN, RIGHT JOIN, FULL OUTER JOIN
- [ ] Hash join, nested loop join
- [ ] GROUP BY, HAVING
- [ ] COUNT, SUM, AVG, MIN, MAX
- [ ] ORDER BY, LIMIT, OFFSET
- [ ] DISTINCT

## Phase 3 — Transactions + Constraints
- [ ] Write-Ahead Log (WAL)
- [ ] BEGIN, COMMIT, ROLLBACK
- [ ] ACID guarantees
- [ ] MVCC (multi-version concurrency control)
- [ ] PRIMARY KEY enforcement
- [ ] FOREIGN KEY enforcement
- [ ] UNIQUE constraint
- [ ] NOT NULL constraint
- [ ] CHECK constraint
- [ ] Crash recovery (redo from WAL on startup)

## Phase 4 — Subqueries + Optimizer
- [ ] Scalar subqueries
- [ ] IN / NOT IN with subquery
- [ ] EXISTS / NOT EXISTS
- [ ] Correlated subqueries
- [ ] Predicate pushdown
- [ ] Projection pruning
- [ ] Index selection
- [ ] Cost-based join ordering
- [ ] Basic statistics (table row counts, column histograms)

## Phase 5 — Server Mode + Drivers
- [ ] TCP server (async, tokio)
- [ ] NimbleDB wire protocol
- [ ] Session management
- [ ] Basic authentication
- [ ] CLI client (nimble REPL)
- [ ] Node.js driver (npm package, async/await)
- [ ] Java driver (JDBC-compatible)

## Phase 6 — Embedded Mode
- [ ] C ABI FFI (nimbledb_open, nimbledb_exec, nimbledb_close, etc.)
- [ ] C header generation (cbindgen)
- [ ] Node.js native addon (napi-rs)
- [ ] Java JNI bindings
- [ ] Documentation for embedding