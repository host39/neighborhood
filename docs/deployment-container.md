# Container Deployment

The [API image](../apps/api/Dockerfile) runs a static Rust server as UID and GID `10001`. The `scratch` image contains only `/server` and a CA bundle. It needs PostgreSQL and an external reverse proxy for HTTPS. Serve the web bundle separately.

## Build and Run

Build from the repository root after reviewing the embedded SQL in `packages/database/migrations/`.

```bash
docker build -f apps/api/Dockerfile -t neighborhood-api .
```

Create the PostgreSQL database first. Store the [API environment](./env.md) outside the repository, for example in a protected `/etc/neighborhood/api.env` file. Set `ENVIRONMENT=production`, set `AUTH_PUBLIC_URL` to the `https` address that the proxy gives the API, make new `AUTH_OPAQUE_SETUP` and `AUTH_ENCRYPTION_KEY` values ([Authentication](./env.md#authentication)), set `COMMUNITY_TIME_ZONE` and supply `DB_HOST`, `DB_PORT`, `DB_NAME`, `DB_USER` and `DB_PASSWORD`. Use a hostname reachable from the container. PostgreSQL TLS verification defaults to on in production. For a private CA, mount its certificate read-only and set `DB_SSL_ROOT_CERT` to the path inside the container.

`docker run --rm neighborhood-api opaque-setup` prints a new `AUTH_OPAQUE_SETUP`. Keep it and `AUTH_ENCRYPTION_KEY` in your secret store and in a backup apart from the database's.

For a reverse proxy running on the host, publish the HTTP port on loopback.

```bash
docker run -d --name neighborhood-api --read-only \
  --env-file /etc/neighborhood/api.env \
  -p 127.0.0.1:3000:3000 neighborhood-api
curl --fail http://127.0.0.1:3000/health/ready
```

Run the probe once the server logs `api.server.listening`. On the first start it also logs a setup token (`rsauth.setup.token-issued`) unless `AUTH_SETUP_TOKEN` is set: whoever registers with it becomes the administrator. Terminate TLS at the proxy and forward requests to `http://127.0.0.1:3000`. For a proxy in Docker, use a shared private network and forward to `http://neighborhood-api:3000` without publishing the port. Keep the API off the public network.

The server closes a connection that has not sent its request headers within 10 seconds, holds at most 1,024 connections at once (more wait to be accepted), and answers `408` with `REQUEST_TIMEOUT` when a request, including reading its body, takes longer than 30 seconds, or 120 seconds for the assistant (`Limits` in `apps/api/src/helpers/serve.rs`, `REQUEST_TIMEOUT` in `packages/middleware/src/deadline.rs`). Change those values for long uploads or busy servers; the proxy's own timeouts should not be shorter.

### Live Updates and Push

Open clients keep a connection to `/api/events` ([ADR-007](./adr/007-live-news-and-push.md)). The proxy must pass that response on as it arrives. nginx does, because the server sends `X-Accel-Buffering: no`; turn off buffering for the path on other proxies, and keep the proxy's read timeout above 15 seconds. The server holds at most 768 streams, so other requests always find a connection.

The server listens for changes on a database connection of its own. Connect it to PostgreSQL directly, not through a pooler in transaction mode.

To tell residents about a visitor while the app is closed, add a key and a contact to the [environment](./env.md#push). The server then needs outbound HTTPS to the push services. Keep the key in your secret store.

```bash
docker run --rm neighborhood-api push-key
```

## Migrations

By default (`AUTO_MIGRATE=true`), startup applies pending [migrations](./adr/002-database-migrations-and-seed.md) under a PostgreSQL advisory lock before binding the HTTP port. The database account needs schema migration privileges. Back up persistent data before upgrading. Startup never seeds data or changes roles.

To use an API account without schema privileges, run a one-off command with separate migration credentials before starting each release.

```bash
docker run --rm --read-only --env-file /etc/neighborhood/migrate.env neighborhood-api migrate
```

This invokes `/server migrate` and exits. Supply the same database and environment settings as the API with a user allowed to apply SQL. Supply `DB_READONLY_PASSWORD` on this command to manage the database's read-only role.

Set `AUTO_MIGRATE=false` in the API environment and grant the runtime user `SELECT` on `_sqlx_migrations` alongside its application permissions. This mode requires an exact match between successful migration records and the embedded versions and checksums. The manual command also applies rsauth's `auth` schema, which the server checks in the same way; grant the runtime user its permissions on that schema too. Missing history, a mismatch or a database failure stops startup before the server listens.

### Reporting access

PostgreSQL roles are shared by the cluster. Neighborhood creates `<DB_NAME>_readonly` by default, or the name in `DB_READONLY_USER`. Switch reporting clients to the new login when migrating. The grant removes the legacy `readonly` role's explicit `CONNECT` permission on this database. Have the cluster operator review its remaining grants before retiring the legacy role.

The optional reporting grant removes `PUBLIC` connect access to the target database. Grant `CONNECT` explicitly to any separate API, monitoring, or operator roles that need it before enabling reporting. The migration role keeps access.

On the other connectable databases in the cluster, including `postgres` and `template1` when applicable, the operator must remove `PUBLIC` connect access and preserve access for the intended roles. PostgreSQL gives `PUBLIC` access to newly created databases by default, so repeat that setup when provisioning a database. The manual grant fails if the reporting role can connect to any other database or already has direct grants there. A failed grant leaves the password and grants as they were.

Run the isolated reporting check with `bash scripts/test-readonly.sh target/debug/server` after building the server.

## Health Checks

Probe the server from the host or proxy. The runtime image has no shell or HTTP client.

| Probe | Path |
| --- | --- |
| Liveness | `GET /health` |
| Readiness | `GET /health/ready` returns `503` if PostgreSQL becomes unreachable after startup |

On `SIGTERM` the server stops accepting connections, ends the live streams, gives in-flight requests 8 seconds to finish, drops the rest and closes the pool. `docker stop` kills a container after 10 seconds, so raise its `--time` together with `Limits::shutdown` in `apps/api/src/helpers/serve.rs`.

## Web App

The encryption is Rust compiled to WebAssembly, so the build needs Rust too. `make tools` installs the target and `wasm-bindgen`.

```bash
pnpm install --frozen-lockfile
make wasm
PUBLIC_API_URL=https://api.example.com pnpm --filter @neighborhood/web build
```

`PUBLIC_API_URL` and the server's `AUTH_PUBLIC_URL` have to be the same address. Otherwise nobody can sign in.

Serve `apps/web/dist` from a static host over HTTPS. Browsers offer the camera, push and the installed app only there. [pwa.md](pwa.md#serving-it) has the headers.

- Answer every path outside `/static/` that is no file with `index.html`, for client-side routes.
- Files under `/static/` have their hash in the name, so they can be cached for a year. Send everything else with `Cache-Control: no-cache`.
- Compress HTML, JavaScript, CSS, SVG and `application/wasm`.
- Add the web origin (`https://app.example.com`) to the API's `CORS_ALLOWED_ORIGINS`.

Messages are opened in this app, so whoever can inject a script into it can read them. Send a Content Security Policy. The app needs no more than this, with the origin of your API:

```text
default-src 'none'; script-src 'self' 'wasm-unsafe-eval'; style-src 'self'; img-src 'self' blob: data:; font-src 'self'; connect-src 'self' https://api.example.com; manifest-src 'self'; worker-src 'self'; base-uri 'none'; form-action 'none'; frame-ancestors 'none'
```
