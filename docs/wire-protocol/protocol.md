# NimbleDB Wire Protocol (Phase 5)

## Overview

NimbleDB uses a simple binary protocol over TCP, inspired by PostgreSQL's frontend/backend protocol.

## Message Format

```
[ 1 byte: message type ] [ 4 bytes: payload length ] [ N bytes: payload ]
```

## Client → Server Messages

| Type | Byte | Payload |
|------|------|---------|
| Query | `Q` | UTF-8 SQL string |
| Terminate | `X` | empty |

## Server → Client Messages

| Type | Byte | Payload |
|------|------|---------|
| DataRow | `D` | column count (2B) + [length (4B) + bytes] per column |
| RowDescription | `T` | column count (2B) + [name + type] per column |
| CommandComplete | `C` | tag string (e.g. "SELECT 3", "INSERT 0 1") |
| ErrorResponse | `E` | error message UTF-8 string |
| ReadyForQuery | `Z` | status byte: `I`dle, `T`ransaction, `E`rror |

## Default Port

`5433` (avoids conflict with PostgreSQL on 5432)