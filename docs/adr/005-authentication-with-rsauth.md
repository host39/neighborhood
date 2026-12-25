# ADR-005: Authentication With rsauth

## Status

Accepted

## Context

Administrators, residents and gate staff sign in, keep sessions and hold roles. Password storage, sessions, lockout and rate limits are easy to get subtly wrong. [rsauth](https://github.com/atb00ker/rsauth) is our shared library for them, on the same stack (sqlx, Postgres, axum, utoipa), and the [RustInit template](https://github.com/atb00ker/template-rust-init/blob/main/docs/adr/005-authentication-with-rsauth.md) asks applications that need sign-in to use it.

## Decision

Neighborhood uses rsauth for accounts, sessions and roles, and writes none of that itself. It is pinned to a commit until rsauth publishes a release.

- `rsauth::migrate` runs before the application's migrations, at startup and in the manual commands. With `AUTO_MIGRATE=false` both schemas are checked and not changed.
- Application tables reference `auth.users (id)`. There is no second user table.
- One module names rsauth: `apps/api/src/helpers/auth.rs`. The template suggests `packages/middleware`; here the module also starts rsauth and mounts its routes, which belongs to the composition root, and the other applications keep it in the same place.
- rsauth's routes are at `/api/auth` and `/api/admin/users`. Everything else under `/api` is behind its guard, which loads the account on every request, so a disabled account or a revoked session loses access at once.
- Core knows an `Actor` (id and role) and an `Accounts` port for names, not rsauth.
- Only the password method is built in. Others need a Cargo feature and their settings.
- A sign-in is made for one server ([rsauth's ADR-027](https://github.com/atb00ker/rsauth/blob/main/docs/adr/027-sign-in-bound-to-the-server.md)). The web app binds it to the address it was built for, never to one that a server names.
- The browser keeps the device token of a sign-in for each username, also after signing out. A stranger who guesses passwords cannot lock a person out there. The token opens nothing.
- `AUTH_ENCRYPTION_KEY` is required, so names are never stored in plain text.

## Consequences

### Positive

- Fixes to sign-in arrive with a version bump.
- The server never sees a password, and a stolen database holds no readable name.

### Negative

- Losing `AUTH_OPAQUE_SETUP` ends every password, and losing `AUTH_ENCRYPTION_KEY` every name. Both need a backup apart from the database.
- Names are sealed, so the directory is searched and sorted in the server's memory rather than in SQL. That suits a community of some thousand people.

## References

- [rsauth integration guide](https://github.com/atb00ker/rsauth/blob/main/docs/integration.md)
- [ADR-006: Roles and Residency](./006-roles-and-residency.md)
