# Environment Variables

`make setup` copies the samples when the targets are missing:

| App | Sample | Target |
| --- | --- | --- |
| API | `apps/api/.env.sample` | `apps/api/.env.local` |
| Web | `apps/web/.env.example` | `apps/web/.env.local` |

Rust binaries read the process environment only. `scripts/with-env.sh <file> <command>` loads a file first (variables already set in the shell win), which is how `make dev`, `make migrate`, `make seed`, and the [Postgres tests](../CLAUDE.md#local-checks) use `apps/api/.env.local`.

Invalid or missing variables stop the process with a dotted key and every offending name, for example `api.config.env.invalid ENVIRONMENT, PORT`.

## API (`apps/api/.env.local`)

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `ENVIRONMENT` | Yes | none | `local`, `development`, `staging`, or `production` |
| `HOST` | No | `127.0.0.1` | Bind address (`0.0.0.0` in containers) |
| `PORT` | No | `3000` | HTTP port |
| `LOG_LEVEL` | No | `info` | `debug`, `info`, `warn`, or `error` |
| `CORS_ALLOWED_ORIGINS` | No | none | Comma-separated origins browsers may call from, each exactly as the browser sends it: scheme, host, and a port unless it is the default (`https://app.example.com`, `tauri://localhost`). No wildcards, paths, trailing slashes, or default ports (`:443` for `https`); an entry in another form stops the server at startup. `http://localhost` and `http://127.0.0.1` on any port are always allowed in `local` |
| `COMMUNITY_TIME_ZONE` | No | `UTC` | IANA name of the community's time zone, for example `Asia/Kolkata`. The hours of recurring passes are in it |
| `VISITOR_RETENTION_DAYS` | No | `90` | Days until visits, visitor requests with their photos, and ended passes are deleted |
| `AUTO_MIGRATE` | No | `true` | Apply pending migrations before listening. `false` requires [manually applied migrations](./deployment-container.md#migrations) and only verifies their history |
| `DB_HOST` | Yes | none | Postgres host |
| `DB_PORT` | Yes | none | Postgres port |
| `DB_NAME` | Yes | none | Postgres database name |
| `DB_USER` | Yes | none | Postgres username |
| `DB_PASSWORD` | Yes | none | Postgres password (inject from your secret store outside `local`) |
| `DB_SSL` | No | off for `local`, on elsewhere | `true` or `false`; overrides the default |
| `DB_SSL_ROOT_CERT` | No | bundled Mozilla roots | PEM file with the CA that signed the server certificate (for example a cloud provider bundle) |
| `DATABASE_URL` | Tests only | none | Postgres server on which each database test makes its own throwaway database |
| `DB_READONLY_USER` | No | `<DB_NAME>_readonly` | Optional reporting role name for `make migrate` or `server migrate`. Use an unclaimed alphanumeric identifier with optional underscores, starting with a letter or underscore, up to 63 bytes |
| `DB_READONLY_PASSWORD` | No | none | Set to enable read-only role management for manual migrations |

With SSL on, connections use `verify-full`: the certificate must chain to a trusted root and match `DB_HOST`.

## Push

Tells residents about a visitor while the app is closed ([ADR-007](./adr/007-live-news-and-push.md)). It is off unless both `PUSH_KEY` and `PUSH_CONTACT` are set. Setting only one stops the server at startup.

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `PUSH_KEY` | No | none | The server's secret key towards push services. Make one with `server push-key`. With another key, every device has to subscribe again |
| `PUSH_CONTACT` | No | none | How a push service reaches you when something is wrong: `mailto:admin@example.com` or an `https` address. Push services see it |
| `PUSH_PRIVATE_HOSTS` | No | none | Comma-separated host names of push services in your own network, for example a self-hosted ntfy. Devices name their push service themselves, so the server refuses private addresses for every other host |

A push service needs `https` with a certificate from a public authority. A private one is not supported.

## Assistant

Lets administrators ask questions in plain words ([ADR-010](./adr/010-assistant.md)). It is off unless both `AI_URL` and `AI_MODEL` are set. Setting only one stops the server at startup. The model server receives the names, bills, tickets and visitors that a question needs.

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `AI_URL` | No | none | The base address of an OpenAI-compatible API, for example `http://localhost:11434/v1` for Ollama. The server adds `/chat/completions`. Use `http` only inside your own network |
| `AI_MODEL` | No | none | The name of the model. It has to support tool calls |
| `AI_KEY` | No | none | Sent as a bearer token |

## Migrate and Seed Binaries

The local `migrate` binary and `server migrate` apply migrations even when `AUTO_MIGRATE=false`. Only these manual commands use `DB_READONLY_*`. Avoid passing those credentials to the running API. See [Reporting access](./deployment-container.md#reporting-access) for cluster prerequisites.

The manual commands and `seed` use the database connection settings above. Only `seed` reads `SEED_*` variables.

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `ENVIRONMENT` | Yes | none | `seed` refuses to run in `production` |
| `LOG_LEVEL` | No | `info` | Log level |
| `SEED_DIR` | No | `packages/database/seed` | Root folder that holds seed folders |
| `SEED_SKIP_IF_POPULATED` | No | none | `1` enables `SEED_SKIP_QUERY` |
| `SEED_SKIP_QUERY` | No | none | SQL returning one boolean; `true` skips seed |

## Authentication

Sign-in is [rsauth](https://github.com/atb00ker/rsauth) with passwords (OPAQUE: the server never sees a password). It reads these variables; its [reference](https://github.com/atb00ker/rsauth/blob/main/docs/reference.md) lists the rest. A variable that starts with `AUTH_` and has no effect, such as one of a sign-in method that is not built in, stops the server at startup.

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `AUTH_PUBLIC_URL` | Yes | none | The address the web app calls this server at, the same as its `PUBLIC_API_URL`, without a path: `https://api.example.com`. `http://` works for `localhost` only. Every sign-in is made for this address, so with another value nobody can sign in |
| `AUTH_OPAQUE_SETUP` | Yes | none | The root secret of password sign-in. Make one with `server opaque-setup`. Every password stops working when it is lost, so back it up apart from the database |
| `AUTH_ENCRYPTION_KEY` | Yes | none | Seals people's names in the database: 32 random bytes as base64url (`openssl rand -base64 32 \| tr '+/' '-_' \| tr -d '='`) |
| `AUTH_SETUP_TOKEN` | No | random, logged once | Proves that whoever registers the first account, the administrator, runs the server. The sample's value is refused outside `local` |
| `AUTH_REGISTRATION` | No | `off` | `open` lets people sign up by themselves, `pending` after an administrator approves. Without a household, a new account sees nothing of the community |
| `AUTH_LOCKOUT_MAX_MINUTES` | No | `60` | The longest lock after wrong passwords. Browsers where the person signed in before are not locked by other people's attempts |
| `AUTH_TRUSTED_PROXIES` | No | none | Addresses of reverse proxies whose `X-Forwarded-For` counts for the limits per address |

`AUTH_VAULT` is always on here, whatever it is set to: messages between neighbors are encrypted with it ([ADR-008](./adr/008-encrypted-messages.md)).

The values in `.env.sample` are public. Never use them outside `local`.

rsauth's roles mean the following here ([ADR-006](./adr/006-roles-and-residency.md)):

| rsauth role | Here |
| --- | --- |
| `administrator` | Runs the community |
| `manager` | Works at the gate |
| `user` | A resident, once an administrator adds the account to a household |

Public routes (no token required): `/`, `/health`, `/health/ready`, and rsauth's sign-in routes under `/api/auth`. In `local`, `/doc` and `/ui` are open too; elsewhere they do not exist ([OpenAPI](./openapi.md)).

## Web (`apps/web/.env.local`)

| Variable | Required | Default | Description |
| --- | --- | --- | --- |
| `PUBLIC_API_URL` | For production builds | `http://localhost:3000` in development | Base URL for API requests from the browser (inlined at build time). The server's `AUTH_PUBLIC_URL` has to name the same address |
