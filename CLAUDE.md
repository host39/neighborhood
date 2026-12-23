# Neighborhood Development

Before starting a substantial task, check the current [DotMCP development working agreement](https://github.com/atb00ker/dotmcp/blob/main/development/CLAUDE.md) and its linked rules and skills on the default branch. Follow the guidance relevant to the task alongside the user’s latest instructions and this repository’s instructions. If DotMCP is unavailable, use the owner’s reviewed brief and local guidance, and report the access limitation.

Start with the [DotMCP development working agreement](https://github.com/atb00ker/dotmcp/blob/main/development/CLAUDE.md). Follow its links for the current task, including planning, review and shipping. This file maps those steps to the workspace. When private DotMCP access is unavailable, use the owner's reviewed brief and the repository's own instructions.

## Workspace

| Area | Local guidance |
| --- | --- |
| Layers and dependencies | [Architecture](.claude/skills/architecture/SKILL.md), [ADR-001](docs/adr/001-domain-driven-design.md) and [boundary checks](boundaries.config.mjs) |
| Domain features | [Add a domain](.claude/skills/add-domain/SKILL.md) in `packages/core`, implement ports in `packages/database` and wire services in `apps/api` |
| HTTP and shared types | [API response patterns](.claude/skills/api-response-patterns/SKILL.md), [contract generation](docs/adr/004-contracts-and-type-sharing.md) and [Bruno tests](.claude/skills/bruno-tests/SKILL.md) |
| Authentication | [RSAuth integration](.claude/rules/rsauth.md) in `apps/api/src/helpers/auth.rs`, and [roles and residency](docs/adr/006-roles-and-residency.md) |
| Live updates and push | [ADR-007](docs/adr/007-live-news-and-push.md): `packages/database/src/news.rs`, `apps/api/src/helpers/{news,push}.rs` and `packages/push` |
| Search and assistant | [ADR-010](docs/adr/010-assistant.md): `packages/core/src/domains/{search,assistant}` ask the other services as the caller, and `packages/assistant` is the model's client |
| Encrypted messages | [ADR-008](docs/adr/008-encrypted-messages.md): `packages/vault` is the client side, `Keyrings` in `apps/api/src/helpers/auth.rs` the server's check |
| Product | [Requirements](docs/product/requirements.md) and [what covers each](docs/product/coverage.md) |
| Database and runtime | [SQLx migrations](.claude/rules/migrations.md), [container deployment](docs/deployment-container.md) and [environment variables](docs/env.md) |
| Logs and errors | [Structured logging](.claude/rules/structured-logging.md) and [error messages](.claude/skills/dotted-error-messages/SKILL.md) |
| Web and assets | [Page titles](.claude/rules/document-titles.md), [shared styles](.claude/rules/shared-css-styles.md), [illustrations](.claude/skills/undraw-illustrations/SKILL.md) and [brand assets](.claude/skills/brand-kit/SKILL.md) |
| Install and offline use | [Progressive web app](docs/pwa.md): list every path the server answers in `serverPaths` |
| Maintenance | [Version files and migration hook](.claude/skills/version-bump/SKILL.md), [dependency updates](docs/dependency-updates.md) and [template conventions](https://github.com/atb00ker/template-rust-init/blob/main/docs/template/README.md) |

The [package map](README.md#package-map) describes the checkout. Read applicable [path rules](.claude/rules/) for the files you touch. The API uses port 3000 and the web dev server uses 4000 by default.

## Local Checks

Select checks using [DotMCP's verification guidance](https://github.com/atb00ker/dotmcp/blob/main/development/skills/run-checks/SKILL.md) and the repository's [CI path selection](scripts/ci-scope.sh). Run commands from the workspace root.

| Change | Commands |
| --- | --- |
| Markdown, rules or skills | `pnpm check:markdown` and `pnpm exec markdownlint ".claude/**/*.md"` for hidden instructions. Verify changed links and examples. |
| Rust | `cargo fmt --all --check`, `cargo clippy --workspace --all-targets --all-features -- -D warnings`, `bash scripts/lint-rust-imports.sh`, `cargo test --workspace`, `pnpm boundaries` |
| Web | `make wasm` (after `make tools`), `pnpm check:all`, `pnpm type-check`, `pnpm test`, `pnpm --filter @neighborhood/web build` |
| Contracts | `make contracts` regenerates `packages/contracts/ts/generated/`. Review new files, update the Zod validators and check API and web consumers. |
| Database or API behavior | `bash scripts/with-env.sh apps/api/.env.local cargo test --workspace -- --ignored` runs PostgreSQL tests. `bash scripts/test-bruno.sh` runs API tests and can start the server. Verify that both use isolated fixtures first. |
| Integrated workspace or dependency changes | `make check` formats files, runs lint, type checks, tests and boundaries. CI regenerates TypeScript bindings to check for drift. After a dependency change, `make audit` checks advisories, licenses and sources against [`deny.toml`](deny.toml); the Security workflow runs it too. |

Use `make help` to discover the targets.

After a Biome upgrade, run `pnpm biome migrate --write` if fields are deprecated. Keep the local schema path in `biome.json`.

## Neighborhood Rules

- Rules live in `packages/core`: services decide who may do what, and handlers and repositories do not. Whether somebody is a resident is only asked through `Residency`.
- A record of another household answers `404`, never `403`.
- Decisions that race (the last place of a slot, a single pass, an answer to a visitor, a month's bills) are settled in one SQL statement or behind a row lock, and each has a test with concurrent requests.
- Money is a whole number of minor units with its currency. A bill keeps the area and the rate it was made from.
- Notifications are saved in the transaction of what they announce. A neighbor's post tells only those who follow them.
- What a client may hear at once goes through `News`, sent in the same transaction, with ids and no names.
- No names, messages, codes or photos in logs, and none in the readonly role's grants (`SCHEMA_TABLES`).
- The server never gets the text of a message. Encryption happens in `packages/vault`, with rsauth's functions only.
- Services take the time from the `Clock` port, so tests can move it.
- Before `1.0.0` there is no backward compatibility: delete old code, and edit the first migration instead of adding one.

## Local Safeguards

- [Claude permissions](.claude/settings.json) govern local commands. `make setup`, `make dev` and `make dev-api` start infrastructure. Setup also migrates and seeds. Starting the server can apply migrations. Keep configured database changes and resets under developer control. `make clean` deletes the database volume.
- Husky runs [staged checks](.husky/pre-commit) and the [push guard](.husky/pre-push). Refresh the cached default after a branch change with `git remote set-head origin --auto`. The [local deletion helper](scripts/delete-merged-branch) requires verified ancestry. Follow [DotMCP shipping](https://github.com/atb00ker/dotmcp/blob/main/development/skills/ship-change/SKILL.md) for rebased changes.
