// Dependency boundaries between workspace crates, checked by `pnpm boundaries`
// (scripts/boundaries.mjs). Cargo already limits a crate to what its Cargo.toml lists; these
// rules stop the wrong entries from being added there.
//
// `from` is a crate name; `to` lists crates it must not depend on directly (normal or build
// dependencies; dev-dependencies are only compiled for tests and are not checked).
// `only` lists everything a crate may depend on, so a new dependency fails until it is approved.

// Accounts and sign-in come from rsauth, through its `rsauth` facade only. `apps/api` uses it (in
// `helpers/auth.rs`, which a test there checks), `packages/database` runs its migrations, and
// `packages/vault` uses its client side.
const RSAUTH_INNER = [
  "rsauth-axum",
  "rsauth-contracts",
  "rsauth-core",
  "rsauth-crypto",
  "rsauth-opaque",
  "rsauth-postgres",
  "rsauth-vault",
];
const RSAUTH = ["rsauth", ...RSAUTH_INNER];

/** @type {{ forbidden: { name: string, severity: "error" | "warn", comment: string, from: string, to?: string[], only?: string[] }[] }} */
export default {
  forbidden: [
    {
      name: "core-approved-only",
      severity: "error",
      comment:
        "packages/core may depend on these crates only. Put IO, frameworks and SDKs behind a port in an adapter crate; only the owner approves a new one (DotMCP domain-driven-design skill)",
      from: "neighborhood-core",
      only: ["async-trait", "futures-util", "jiff", "serde_json", "thiserror", "uuid"],
    },
    {
      name: "core-no-infrastructure",
      severity: "error",
      comment:
        "packages/core must not depend on database, apps, contracts, or HTTP/database/logging implementations",
      from: "neighborhood-core",
      to: [
        "neighborhood-api",
        "neighborhood-assistant",
        "neighborhood-contracts",
        "neighborhood-database",
        "neighborhood-logger",
        "neighborhood-middleware",
        "neighborhood-push",
        "axum",
        "hyper",
        "sqlx",
        "tower",
        "tower-http",
        "tracing-subscriber",
        "utoipa",
        ...RSAUTH,
      ],
    },
    {
      name: "database-no-apps",
      severity: "error",
      comment: "packages/database must not depend on apps or HTTP crates",
      from: "neighborhood-database",
      to: [
        "neighborhood-api",
        "neighborhood-middleware",
        "axum",
        "tower-http",
        "utoipa",
        ...RSAUTH_INNER,
      ],
    },
    {
      name: "middleware-no-database",
      severity: "error",
      comment: "packages/middleware must not depend on packages/database",
      from: "neighborhood-middleware",
      to: ["neighborhood-database", "sqlx", ...RSAUTH],
    },
    {
      name: "logger-no-database",
      severity: "error",
      comment: "packages/logger must not depend on packages/database",
      from: "neighborhood-logger",
      to: ["neighborhood-database", "sqlx", ...RSAUTH],
    },
    {
      name: "push-no-database",
      severity: "error",
      comment: "packages/push sends messages; what to send and to whom is core's",
      from: "neighborhood-push",
      to: [
        "neighborhood-api",
        "neighborhood-contracts",
        "neighborhood-database",
        "axum",
        "sqlx",
        ...RSAUTH,
      ],
    },
    {
      name: "assistant-no-database",
      severity: "error",
      comment: "packages/assistant talks to the model; what the model may look up is core's",
      from: "neighborhood-assistant",
      to: [
        "neighborhood-api",
        "neighborhood-contracts",
        "neighborhood-database",
        "axum",
        "sqlx",
        ...RSAUTH,
      ],
    },
    {
      name: "vault-client-only",
      severity: "error",
      comment: "packages/vault runs in the browser and shares nothing with the server",
      from: "neighborhood-vault",
      to: [
        "neighborhood-api",
        "neighborhood-contracts",
        "neighborhood-core",
        "neighborhood-database",
        "neighborhood-logger",
        "neighborhood-middleware",
        "neighborhood-push",
        "axum",
        "sqlx",
        "tokio",
        ...RSAUTH_INNER,
      ],
    },
    {
      name: "contracts-no-infrastructure",
      severity: "error",
      comment: "packages/contracts must stay transport-agnostic (no database, apps, axum, or sqlx)",
      from: "neighborhood-contracts",
      to: ["neighborhood-api", "neighborhood-database", "axum", "sqlx", ...RSAUTH],
    },
    {
      name: "api-rsauth-facade",
      severity: "error",
      comment: "apps/api uses rsauth's facade; its inner crates may change in any release",
      from: "neighborhood-api",
      to: RSAUTH_INNER,
    },
  ],
};
