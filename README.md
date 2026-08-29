# NimbleDB

> A fast, persistent, SQL-capable database engine. Zero config. Single binary. Server or embedded.

**Status:** 🚧 Phase 1 — Core Engine (active development)

## Why NimbleDB

| | SQLite | PostgreSQL | Redis | **NimbleDB** |
|---|---|---|---|---|
| Full SQL | ✅ | ✅ | ❌ | ✅ |
| Network mode | ❌ | ✅ | ✅ | ✅ |
| Embedded mode | ✅ | ❌ | ❌ | ✅ |
| Zero config | ✅ | ❌ | ❌ | ✅ |
| Async drivers | ❌ | ✅ | ✅ | ✅ |
| Single binary | ✅ | ❌ | ❌ | ✅ |

## Quick Start (when Phase 5 ships)

```bash
# Start server
./nimbledb-server --port 5433

# Connect with CLI
nimble --port 5433

# Query
nimble> CREATE TABLE users (id INTEGER PRIMARY KEY, name TEXT NOT NULL);
nimble> INSERT INTO users VALUES (1, 'Yashwanth');
nimble> SELECT * FROM users WHERE id = 1;
```

## Architecture

See [docs/architecture/overview.md](docs/architecture/overview.md)

## Roadmap

See [ROADMAP.md](ROADMAP.md)

## Contributing

See [CONTRIBUTING.md](CONTRIBUTING.md)

## License

MIT