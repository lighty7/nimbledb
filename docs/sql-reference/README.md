# NimbleDB SQL Reference

This documents the SQL dialect NimbleDB supports, built up phase by phase.

## Phase 1

### CREATE TABLE
```sql
CREATE TABLE users (
    id      INTEGER PRIMARY KEY,
    name    TEXT    NOT NULL,
    email   TEXT    UNIQUE,
    active  BOOLEAN DEFAULT TRUE
);
```

### INSERT
```sql
INSERT INTO users (id, name, email) VALUES (1, 'Alice', 'alice@example.com');
```

### SELECT
```sql
SELECT id, name FROM users WHERE active = TRUE;
SELECT * FROM users WHERE id = 1;
```

### DROP TABLE
```sql
DROP TABLE users;
```

## Phase 2 (coming)
JOINs, GROUP BY, HAVING, aggregates, ORDER BY, LIMIT

## Phase 3 (coming)
Transactions, constraints

## Phase 4 (coming)
Subqueries