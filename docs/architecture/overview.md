# NimbleDB Architecture Overview

## High-Level Layers

```
┌─────────────────────────────────────────┐
│           Client Drivers                │  Node.js, Java, CLI
├─────────────────────────────────────────┤
│           Wire Protocol (TCP)           │  nimbledb-server
├─────────────────────────────────────────┤
│         SQL Executor Pipeline           │  nimbledb-sql
│  Parser → Binder → Planner →           │
│  Optimizer → Executor                   │
├─────────────────────────────────────────┤
│         Catalog + Index Layer           │  nimbledb-core
│  TableSchema, B-Tree indexes            │
├─────────────────────────────────────────┤
│         Storage Engine                  │  nimbledb-core
│  BufferPool → DiskManager → Pages      │
├─────────────────────────────────────────┤
│         WAL (Crash Recovery)            │  nimbledb-core
└─────────────────────────────────────────┘
```

## Crate Map

| Crate | Role |
|-------|------|
| `nimbledb-core` | Storage engine, B-Tree, buffer pool, WAL, catalog, types |
| `nimbledb-sql` | SQL parser, binder, planner, optimizer, executor |
| `nimbledb-server` | TCP server, wire protocol, session, auth |
| `nimbledb-cli` | Interactive SQL shell |
| `nimbledb-embedded` | C ABI FFI layer for embedding |

## Data Flow — A SELECT Query

```
Client sends: "SELECT name FROM users WHERE id = 1"
     ↓
[Server] receives raw bytes over TCP
     ↓
[Parser] SQL string → AST (sqlparser-rs)
     ↓
[Binder] resolve "users" → TableSchema, "name" → ColumnDef
     ↓
[Planner] AST → Logical Plan: Filter(Scan(users), id=1) → Project(name)
     ↓
[Optimizer] check if index on id exists → IndexScan instead of SeqScan
     ↓
[Executor] IndexScan("users", id=1) → fetch page via BufferPool → return row
     ↓
[Server] encode row → send DataRow message over TCP
     ↓
Client receives result
```

## Storage Layout on Disk

```
database.ndb
├── Page 0     — Database header + catalog root
├── Page 1-N   — Catalog pages (table schemas)
├── Page N+1   — Table heap pages (actual row data)
└── Page M+1   — B-Tree index pages
```

## Page Layout

```
[ PageHeader 32B | SlotArray → | ← free space | ← Tuples ]
```

- PageHeader: page_id (4B), lsn (8B), num_slots (2B), free_space_offset (2B)
- SlotArray: array of (offset, length) pairs, one per tuple
- Tuples: variable-length, packed from end of page toward start