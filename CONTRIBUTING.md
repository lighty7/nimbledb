# Contributing to NimbleDB

NimbleDB is a learning-in-public project. Contributions, questions, and feedback are all welcome.

## Development Setup

```bash
git clone https://github.com/lighty7/nimbledb.git
cd nimbledb
cargo build
cargo test
```

## Code Style

```bash
cargo fmt       # format
cargo clippy    # lint
cargo test      # test
```

All three must pass before a PR is merged.

## Branch Strategy

- `main` — stable, always compiles and passes tests
- `phase-N` — active development branch per phase
- Feature branches off the active phase branch

## Commit Style

```
feat(core): implement buffer pool LRU eviction
fix(sql): handle NULL in WHERE predicate comparison
docs(arch): add B-Tree design notes
test(core): add page serialization round-trip test
```

## Phase Milestones

Each phase has a GitHub milestone. Work is tracked in Issues.
Check the open milestone before starting something new.