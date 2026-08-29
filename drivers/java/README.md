# nimbledb-java — Java / Spring Boot Driver

> **Status:** Phase 5 — not yet implemented.

Official Java driver for NimbleDB. JDBC-compatible.

```java
NimbleDB db = NimbleDB.connect("localhost", 5433);
ResultSet rs = db.query("SELECT * FROM users WHERE id = ?", 1);
```

For Spring Boot, use the auto-configured `NimbleDBAutoConfiguration`.