# SQL Layer Design

## Pipeline

```
SQL String
   ↓ Parser (sqlparser-rs)
AST (Abstract Syntax Tree)
   ↓ Binder
Bound AST (names resolved to schema objects)
   ↓ Planner
Logical Plan (tree of relational operators)
   ↓ Optimizer
Optimized Logical Plan
   ↓ Physical Planner
Physical Plan (concrete algorithms chosen: HashJoin vs NestedLoop, IndexScan vs SeqScan)
   ↓ Executor (Volcano iterator model)
Rows (streamed to client)
```

## Logical Plan Nodes

| Node | Phase | Description |
|------|-------|-------------|
| Scan | 1 | Full table scan |
| Filter | 1 | Apply WHERE predicate |
| Projection | 1 | Select columns |
| Insert | 1 | Insert rows |
| CreateTable | 1 | DDL |
| IndexScan | 1 | B-Tree point/range lookup |
| Join | 2 | Inner/outer join |
| Aggregate | 2 | GROUP BY + aggregate functions |
| Sort | 2 | ORDER BY |
| Limit | 2 | LIMIT / OFFSET |
| Subquery | 4 | Subquery as expression or table |

## Executor Model

Volcano (iterator) model: each operator exposes `init()`, `next() -> Option<Row>`, `close()`.
Operators are composed into a tree. The root is called repeatedly until it returns `None`.