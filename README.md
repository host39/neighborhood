<!-- markdownlint-disable MD033 MD041 -->

<div align="center">

<img src="docs/brand/logo/svg/neighborhood-icon.svg" width="88" height="88" alt="" />

# Neighborhood

[![Status](https://img.shields.io/badge/status-in%20development-orange)](https://github.com/host39/neighborhood/issues)
[![License](https://img.shields.io/badge/license-AGPL--3.0-blue)](./LICENSE)

</div>

Neighborhood is a simple, self-hosted app for running a residential community, as an open-source alternative to MyGate. It serves the administrators and the committee who run the community, residents, and the staff at the gate and for repairs. It aims to cover a small, reliable set of workflows rather than match MyGate feature for feature:

- **Households and billing**: monthly maintenance bills based on floor area, with extra charges, due dates, reminders and payments marked by hand.
- **Amenities**: a catalog of shared spaces and reservations.
- **Help desk**: tickets that residents raise with the committee, assigned to whoever repairs it.
- **Gate**: guest, delivery and recurring passes, and resident approval for unplanned visitors.
- **Community**: a neighbor directory where residents choose who can contact them, end-to-end encrypted messages, posts, and quiet notification settings.
- **Finding things**: one search over what each person may see, keyboard shortcuts, and optional questions to an AI model of your choice for administrators.

---

## Status

Every workflow above works in the web app, on phones and computers. [What covers each requirement](./docs/product/coverage.md) says what is done, deferred and open. Nothing is released yet, and the database may be reset between versions before `1.0.0`.

---

## Prerequisites

- Rust stable (see `rust-toolchain.toml`; rustup installs it on first build)
- Node.js 22 (see `.nvmrc`) and pnpm 10
- Docker (for the local Postgres database)
- Make (optional, recommended)
- Optional: [`watchexec`](https://github.com/watchexec/watchexec) (`cargo install --locked watchexec-cli`) to restart the API on change

---

## Quick Start

```bash
make tools          # once: the wasm32 target and the wasm-bindgen command
make setup          # install, copy .env.local files, start Postgres, migrate + seed
make wasm           # the encryption of the web app
make dev            # Postgres, API on :3000 + web on :4000
```

The API applies pending PostgreSQL migrations before listening. For manual deployment, see [migration settings](./docs/deployment-container.md#migrations).

Open <http://localhost:4000> and create the administrator with the local setup token in `apps/api/.env.sample`. Then add households, and invite residents and gate staff under Accounts. In `local`, the OpenAPI document is at <http://localhost:3000/doc> and Swagger UI at <http://localhost:3000/ui>.

For a single app:

```bash
make dev-api        # starts Postgres, API only on :3000
make dev-web        # web only on :4000
```

---

## Make Commands

| Command | Description |
| --- | --- |
| `make install` | Install pnpm and Cargo dependencies |
| `make update` | Update dependencies within semver ranges |
| `make update-latest` | Update pnpm dependencies to latest stable; bump Cargo versions in `Cargo.toml` by hand |
| `make setup` | Install, copy env, start DB, migrate, seed |
| `make dev` | Start Postgres, then run API + web in parallel |
| `make dev-api` | Start Postgres, then run the API only |
| `make dev-web` | Run the web dev server only |
| `make migrate` | Apply migrations and optional readonly grants |
| `make seed` | Apply local SQL seed files |
| `make migrations` | Scaffold a migration pair (`name=create_widgets`) |
| `make contracts` | Regenerate TypeScript bindings from the Rust contracts |
| `pnpm db:stop` / `pnpm db:reset` | Stop or reset the Postgres container |
| `make tools` | Install the wasm32 target and the `wasm-bindgen` command |
| `make wasm` | Build the encryption of the web app to WebAssembly |
| `make test` | Rust and TypeScript unit tests |
| `make check` | Format, lint, type-check, run unit tests, and check dependency boundaries |
| `make audit` | Dependency advisories, licenses, and sources by `deny.toml`, plus `pnpm audit --prod` (needs [cargo-deny](https://github.com/EmbarkStudios/cargo-deny) and the network; the Security workflow runs the same) |
| `make build` | Release binaries + production web bundle |
| `make clean` | Wipe build output, dependencies, and the database volume |

After `make update` or `make update-latest`, run `make check` to catch breaking changes. New versions do not wait before `1.0.0`; [dependency updates](./docs/dependency-updates.md) says how the wait comes back.

See [local checks](CLAUDE.md#local-checks) for Postgres and Bruno integration tests.

---

## Package Map

| Path | Package | Responsibility |
| --- | --- | --- |
| `apps/api` | `neighborhood-api` | axum HTTP server, composition root, sign-in with rsauth, OpenAPI routes and manual commands |
| `apps/web` | `@neighborhood/web` | Web app for residents, administrators and the gate (Rsbuild, React Router) |
| `packages/core` | `neighborhood-core` | Domain entities, services, ports, shared errors and types |
| `packages/database` | `neighborhood-database` | Postgres pool, env, migrations, seed, sqlx repositories |
| `packages/middleware` | `neighborhood-middleware` | CORS, error handler, request id, request logger |
| `packages/assistant` | `neighborhood-assistant` | Client of an OpenAI-compatible language model |
| `packages/push` | `neighborhood-push` | Web Push client: encryption, server key and delivery |
| `packages/vault` | `neighborhood-vault` | Client side of encrypted messages, for the web app as WebAssembly |
| `packages/logger` | `neighborhood-logger` | tracing subscriber (readable locally, JSON elsewhere) |
| `packages/contracts` | `neighborhood-contracts` + `@neighborhood/contracts` | Shared DTOs: OpenAPI schemas, TypeScript bindings, Zod schemas |

---

## Environment Variables

See [docs/env.md](./docs/env.md) for the full reference. `make setup` copies `apps/api/.env.sample` to `apps/api/.env.local` and `apps/web/.env.example` to `apps/web/.env.local`.

---

## Documentation

- **Product**: the [idea](./docs/product/idea.md), its [requirements](./docs/product/requirements.md) and [what covers each](./docs/product/coverage.md)
- **Architecture**: [docs/adr/001-domain-driven-design.md](./docs/adr/001-domain-driven-design.md) (layering, dependency rules, adding a domain end to end)
- **Rust backend stack**: [docs/adr/003-rust-backend-stack.md](./docs/adr/003-rust-backend-stack.md)
- **Contracts shared with the web app**: [docs/adr/004-contracts-and-type-sharing.md](./docs/adr/004-contracts-and-type-sharing.md)
- **Migrations and seed**: [docs/adr/002-database-migrations-and-seed.md](./docs/adr/002-database-migrations-and-seed.md)
- **Authentication**: [docs/adr/005-authentication-with-rsauth.md](./docs/adr/005-authentication-with-rsauth.md) and [roles and residency](./docs/adr/006-roles-and-residency.md)
- **Encrypted messages**: [docs/adr/008-encrypted-messages.md](./docs/adr/008-encrypted-messages.md)
- **Web app rather than Tauri**: [docs/adr/009-web-app-on-every-device.md](./docs/adr/009-web-app-on-every-device.md)
- **Environment variables**: [docs/env.md](./docs/env.md)
- **Data on the server**: [docs/server-data.md](./docs/server-data.md) (every stored field, and what encryption covers)
- **OpenAPI / Swagger**: [docs/openapi.md](./docs/openapi.md)
- [Deploy the API container](./docs/deployment-container.md) with PostgreSQL and a reverse proxy for TLS
- [Agent instructions](./CLAUDE.md) for local commands, hooks, path rules and the shared DotMCP working agreement

---

## Brand

Logos, icons, colours and social images are in [`docs/brand`](docs/brand/README.md).

---

## License

[GNU Affero General Public License v3.0](./LICENSE).

The Neighborhood™ name and logo are trademarks of this project and are not covered by the license. See [TRADEMARKS.md](TRADEMARKS.md) before using them anywhere else.
