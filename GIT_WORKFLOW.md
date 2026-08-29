# NimbleDB Git Workflow

This document defines the branch structure, commit format, and push/pull process for NimbleDB.
Everyone contributing to this repo follows this — no exceptions.

---

## SSH Setup (required)

Password auth is disabled on GitHub. You must use SSH.

```bash
# Generate key
ssh-keygen -t ed25519 -C "your@email.com"

# Copy public key
cat ~/.ssh/id_ed25519.pub

# Add to GitHub: https://github.com/settings/keys

# Test
ssh -T git@github.com
# Expected: Hi <username>! You've successfully authenticated...

# Set remote to SSH
git remote set-url origin git@github.com:lighty7/nimbledb.git
```

---

## Branch Structure

```
main
│   Stable. Always compiles. Always passes tests.
│   Never commit directly to main.
│
├── phase-1          Phase 1 active development branch
├── phase-2          Phase 2 (created when phase-1 merges)
├── phase-3          ...and so on
│
└── phase1/feature-name    Feature branch off the active phase branch
    phase1/fix-name        Fix branch off the active phase branch
```

> **Naming note:** `phase-N/slug` (e.g. `phase-1/foo`) is **not valid** — git treats
> `/` as a namespace delimiter, so a branch named `phase-1/foo` conflicts with the
> existing `phase-1` branch. Use `phase1/slug` (no dash before the slash), which
> CI also matches via the `phase-*` trigger.

### Rules

- `main` — protected. Only merged into via PR from a phase branch.
- `phase-N` — the active development branch. One at a time.
- `phase1/slug` — your working branch. Branch off `phase-N`, PR back into `phase-N`.
- Never branch off `main` for features. Always branch off the active phase branch.

---

## Starting a New Phase

```bash
# After phase-N merges to main
git checkout main
git pull origin main
git checkout -b phase-2
git push origin phase-2
```

---

## Daily Workflow

```bash
# 1. Make sure you're on the right branch
git branch

# 2. Pull latest from the phase branch before starting
git checkout phase-1
git pull origin phase-1

# 3. Create your working branch
git checkout -b phase1/implement-page-struct

# 4. Work. Commit often.
git add crates/nimbledb-core/src/storage/page.rs
git commit -m "feat(core): implement Page struct with slot array layout"

# 5. Push your branch
git push origin phase1/implement-page-struct

# 6. Open a PR on GitHub: phase1/implement-page-struct → phase-1
```

---

## Commit Message Format

```
<type>(<scope>): <short description>

[optional body]
```

### Types

| Type | When to use |
|------|-------------|
| `feat` | New feature or implementation |
| `fix` | Bug fix |
| `docs` | Documentation only |
| `test` | Adding or fixing tests |
| `refactor` | Code change that isn't a fix or feature |
| `chore` | Build, CI, tooling changes |
| `perf` | Performance improvement |

### Scopes

| Scope | Crate / Area |
|-------|-------------|
| `core` | nimbledb-core |
| `sql` | nimbledb-sql |
| `server` | nimbledb-server |
| `cli` | nimbledb-cli |
| `embedded` | nimbledb-embedded |
| `drivers` | Node.js or Java drivers |
| `docs` | Documentation |
| `ci` | GitHub Actions |

### Examples

```bash
git commit -m "feat(core): implement BufferPool with LRU eviction"
git commit -m "fix(sql): handle NULL comparison in WHERE predicate"
git commit -m "docs(arch): add B-Tree node layout diagram"
git commit -m "test(core): add page serialization round-trip test"
git commit -m "chore(ci): add cargo clippy step to CI workflow"
git commit -m "feat(sql): implement HashJoin operator for phase 2"
```

---

## Pull Request Rules

- PR title follows the same format as commit messages
- Every PR must pass CI before merging (fmt + clippy + test)
- Squash merge into the phase branch to keep history clean
- Delete the feature branch after merge

### PR Description Template

```
## What this does
Brief description.

## Phase
Phase N — link to milestone

## Testing
- [ ] cargo test passes
- [ ] cargo clippy passes
- [ ] cargo fmt passes
- [ ] Manually tested: describe what you ran

## Notes
Anything reviewers should know.
```

---

## Syncing With Main

If `main` gets updated while you're on a phase branch:

```bash
git checkout phase-1
git pull origin main --rebase
git push origin phase-1 --force-with-lease
```

---

## Quick Reference

```bash
# Where am I?
git branch
git status

# What changed?
git log --oneline -10
git diff

# Pull latest
git pull origin phase-1

# New working branch
git checkout -b phase1/my-feature

# Stage and commit
git add <file>
git commit -m "feat(scope): description"

# Push
git push origin phase1/my-feature

# Undo last commit (keep changes)
git reset --soft HEAD~1

# Throw away all local changes
git checkout -- .
```