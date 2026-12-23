# Domains

Each business domain gets its own module here, following the clean / DDD layout used across our projects:

```text
domains/<domain>/
├── entities.rs               # Domain types with their rules (no I/O)
├── repository.rs             # The repository trait (port), no database code
├── service.rs                # The use cases: who may do what, and in which order
└── mod.rs                    # Public exports for the domain (the barrel)
```

| Domain | What it covers |
| --- | --- |
| `household` | Homes, their members, and `Residency`: who lives where |
| `billing` | Maintenance rates by month, and bills |
| `amenity` | Shared places, their slots, and reservations |
| `ticket` | The help desk |
| `gate` | Passes (`pass.rs`), visitors who wait, their photos, and visits |
| `community` | The directory, contact settings, messages and posts |
| `notification` | What people are told about |
| `search` | One search, through the other services |
| `assistant` | Questions to a language model, and what it may look up |

## Rules

- Entities and services contain business logic only. They never use `axum`, `sqlx`, or any framework crate.
- Repository traits live here; their `sqlx` implementations live in `neighborhood-database`.
- Services return `DomainResult<T>` and fail with `DomainError` variants that carry human-readable messages. HTTP mapping lives in `neighborhood-middleware`.
- Re-export a domain's public API from `packages/core/src/lib.rs`.
- Colocate unit tests in a `#[cfg(test)] mod tests` block at the bottom of the file under test.

See `docs/adr/001-domain-driven-design.md` and the `/add-domain` skill for the full workflow of adding a domain end to end.
