---
paths:
  - "apps/api/src/helpers/auth.rs"
  - "packages/core/src/ports/accounts.rs"
  - "packages/core/src/shared/actor.rs"
  - "packages/core/src/domains/household/residency.rs"
  - "**/*auth*"
  - "**/*session*"
  - "**/*password*"
---

# RSAuth Integration

For account features, follow [DotMCP security](https://github.com/atb00ker/dotmcp/blob/main/development/rules/SECURITY.md) and the [RSAuth integration guide](https://github.com/atb00ker/rsauth/blob/main/docs/integration.md).

`apps/api/src/helpers/auth.rs` is the only module that names `rsauth` ([ADR-005](../../docs/adr/005-authentication-with-rsauth.md)); a test there checks it. Handlers take a `Caller`, and services an `Actor` with one of three roles ([ADR-006](../../docs/adr/006-roles-and-residency.md)). Whether somebody is a resident, and of which households, is only asked through `Residency`. Reference `auth.users (id)` for account relationships and read names through the `Accounts` port, never from the `auth` tables.
