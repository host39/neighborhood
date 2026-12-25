//! Gives each database its own reporting role with access to registered tables.

use sqlx::AssertSqlSafe;

use crate::operations::describe::SCHEMA_TABLES;
use crate::types::{DbPool, ReadonlyConfig};

const STATEMENT_TIMEOUT: &str = "30s";

/// Hands the password to the server as a bound value, readable until the transaction ends. sqlx
/// logs the text of every statement at `debug`, and of slow ones at `warn`, but never the bound
/// values.
const SET_PASSWORD: &str = "SELECT set_config('migrate.readonly_password', $1, true)";

#[derive(Debug, thiserror::Error)]
pub enum GrantError {
    #[error("database.readonly.invalid-identifier")]
    InvalidIdentifier,
    #[error("database.readonly.unknown-omitted-column")]
    UnknownOmittedColumn,
    #[error("database.readonly.no-selectable-columns")]
    NoSelectableColumns,
    #[error("database.readonly.role-already-in-use")]
    RoleInUse,
    #[error("database.readonly.other-database-access")]
    OtherDatabaseAccess,
    #[error("database.readonly.database-mismatch")]
    DatabaseMismatch,
    #[error("database.readonly.query.failed")]
    Query(#[from] sqlx::Error),
}

/// `GRANT SELECT` for one table, limited to the columns that are not omitted.
fn select_grant(
    table: &str,
    all_columns: &[String],
    omitted_columns: &[&str],
    role: &str,
) -> Result<String, GrantError> {
    let quoted_table = quote(table)?;
    if omitted_columns.is_empty() {
        return Ok(format!(
            "GRANT SELECT ON TABLE public.{quoted_table} TO {role};"
        ));
    }

    if omitted_columns
        .iter()
        .any(|omitted| !all_columns.iter().any(|column| column == omitted))
    {
        return Err(GrantError::UnknownOmittedColumn);
    }

    let selectable = all_columns
        .iter()
        .filter(|column| !omitted_columns.contains(&column.as_str()))
        .map(|column| quote(column))
        .collect::<Result<Vec<_>, _>>()?;
    if selectable.is_empty() {
        return Err(GrantError::NoSelectableColumns);
    }

    Ok(format!(
        "GRANT SELECT ({}) ON public.{quoted_table} TO {role};",
        selectable.join(", ")
    ))
}

/// Statements that enable the verified role, run after [`SET_PASSWORD`] in one transaction.
/// `table_grants` sit between the blanket revoke and the default privileges.
fn statements(quoted_database: &str, role: &str, table_grants: Vec<String>) -> Vec<String> {
    let mut statements = vec![
        format!(
            "DO $$\nBEGIN\n  EXECUTE format('ALTER ROLE {role} WITH LOGIN PASSWORD %L', current_setting('migrate.readonly_password'));\nEND\n$$;"
        ),
        format!("GRANT CONNECT ON DATABASE {quoted_database} TO CURRENT_USER;"),
        format!("REVOKE CONNECT ON DATABASE {quoted_database} FROM PUBLIC;"),
        format!("GRANT CONNECT ON DATABASE {quoted_database} TO {role};"),
        format!("GRANT USAGE ON SCHEMA public TO {role};"),
        format!("REVOKE SELECT ON ALL TABLES IN SCHEMA public FROM {role};"),
        // rsauth's accounts, password records and sessions.
        format!("REVOKE ALL ON ALL TABLES IN SCHEMA auth FROM {role};"),
        format!("REVOKE ALL ON SCHEMA auth FROM {role};"),
    ];
    statements.extend(table_grants);
    statements.extend([
        format!("GRANT SELECT ON ALL SEQUENCES IN SCHEMA public TO {role};"),
        format!("ALTER DEFAULT PRIVILEGES IN SCHEMA public GRANT SELECT ON SEQUENCES TO {role};"),
        format!("ALTER ROLE {role} SET default_transaction_read_only = on;"),
        format!("ALTER ROLE {role} SET statement_timeout = '{STATEMENT_TIMEOUT}';"),
        "REVOKE ALL ON FUNCTION pg_catalog.pg_sleep(double precision) FROM PUBLIC;".to_owned(),
        "REVOKE ALL ON FUNCTION pg_catalog.pg_terminate_backend(integer, bigint) FROM PUBLIC;"
            .to_owned(),
        format!("REVOKE ALL ON FUNCTION pg_catalog.pg_sleep(double precision) FROM {role};"),
        format!(
            "REVOKE ALL ON FUNCTION pg_catalog.pg_terminate_backend(integer, bigint) FROM {role};"
        ),
    ]);
    statements
}

/// Applies every statement for the tables in `SCHEMA_TABLES`.
pub async fn grant(
    pool: &DbPool,
    database: &str,
    config: &ReadonlyConfig,
) -> Result<(), GrantError> {
    let role = quote(&config.username)?;
    let marker = format!("Neighborhood read-only role for {database}");
    let mut transaction = pool.begin().await?;
    let (quoted_database, quoted_marker): (String, String) = sqlx::query_as(
        "SELECT quote_ident(current_database()), quote_literal($1::text) WHERE current_database() = $2",
    )
    .bind(&marker)
    .bind(database)
    .fetch_optional(&mut *transaction)
    .await?
    .ok_or(GrantError::DatabaseMismatch)?;
    sqlx::query("SELECT pg_advisory_xact_lock(hashtext('neighborhood.readonly'), hashtext($1))")
        .bind(&config.username)
        .execute(&mut *transaction)
        .await?;

    let owned: Option<bool> = sqlx::query_scalar(
        "SELECT shobj_description(oid, 'pg_authid') IS NOT DISTINCT FROM $2 \
          AND NOT (rolsuper OR rolcreaterole OR rolcreatedb OR rolreplication OR rolbypassrls) \
          AND NOT EXISTS (SELECT FROM pg_catalog.pg_auth_members WHERE roleid = pg_roles.oid OR member = pg_roles.oid) \
         FROM pg_catalog.pg_roles WHERE rolname = $1",
    )
    .bind(&config.username)
    .bind(&marker)
    .fetch_optional(&mut *transaction)
    .await?;
    match owned {
        Some(false) => return Err(GrantError::RoleInUse),
        Some(true) => (),
        None => {
            // A concurrent claim from another database conflicts on the cluster-wide role name.
            sqlx::raw_sql(AssertSqlSafe(format!(
                "CREATE ROLE {role}; COMMENT ON ROLE {role} IS {quoted_marker};"
            )))
            .execute(&mut *transaction)
            .await?;
        }
    }

    let foreign_access: bool = sqlx::query_scalar(
        "SELECT EXISTS ( \
           SELECT FROM pg_catalog.pg_database AS db \
           WHERE db.datname <> current_database() AND ( \
             db.datdba = r.oid OR (db.datallowconn AND has_database_privilege(r.oid, db.oid, 'CONNECT')) \
             OR EXISTS (SELECT FROM aclexplode(db.datacl) WHERE grantee = r.oid) \
           ) \
         ) OR EXISTS ( \
           SELECT FROM pg_catalog.pg_shdepend AS dep \
           WHERE dep.refclassid = 'pg_catalog.pg_authid'::regclass AND dep.refobjid = r.oid \
             AND dep.dbid <> 0 AND dep.dbid <> (SELECT oid FROM pg_catalog.pg_database WHERE datname = current_database()) \
         ) FROM pg_catalog.pg_roles AS r WHERE r.rolname = $1",
    )
    .bind(&config.username)
    .fetch_one(&mut *transaction)
    .await?;
    if foreign_access {
        return Err(GrantError::OtherDatabaseAccess);
    }

    let mut table_grants = Vec::with_capacity(SCHEMA_TABLES.len());
    for table in SCHEMA_TABLES {
        let omitted: Vec<&str> = table
            .omitted_columns
            .iter()
            .map(|column| column.name)
            .collect();
        let columns = if omitted.is_empty() {
            Vec::new()
        } else {
            columns(&mut transaction, table.name).await?
        };
        table_grants.push(select_grant(table.name, &columns, &omitted, &role)?);
    }

    sqlx::query(SET_PASSWORD)
        .bind(&config.password)
        .execute(&mut *transaction)
        .await?;
    for statement in statements(&quoted_database, &role, table_grants) {
        sqlx::raw_sql(AssertSqlSafe(statement))
            .execute(&mut *transaction)
            .await?;
    }
    let legacy_exists: bool = sqlx::query_scalar(
        "SELECT EXISTS (SELECT FROM pg_catalog.pg_roles WHERE rolname = 'readonly')",
    )
    .fetch_one(&mut *transaction)
    .await?;
    if legacy_exists {
        sqlx::raw_sql(AssertSqlSafe(format!(
            "REVOKE CONNECT ON DATABASE {quoted_database} FROM readonly;"
        )))
        .execute(&mut *transaction)
        .await?;
    }
    transaction.commit().await?;
    Ok(())
}

async fn columns(
    transaction: &mut sqlx::Transaction<'_, sqlx::Postgres>,
    table: &str,
) -> Result<Vec<String>, GrantError> {
    let names = sqlx::query_scalar(
        "SELECT column_name::text FROM information_schema.columns \
         WHERE table_schema = 'public' AND table_name = $1 ORDER BY ordinal_position",
    )
    .bind(table)
    .fetch_all(&mut **transaction)
    .await?;
    Ok(names)
}

pub(crate) fn valid_identifier(identifier: &str) -> bool {
    let mut chars = identifier.chars();
    let valid_start = chars
        .next()
        .is_some_and(|first| first.is_ascii_alphabetic() || first == '_');
    identifier.len() <= 63
        && valid_start
        && chars.all(|rest| rest.is_ascii_alphanumeric() || rest == '_')
}

fn quote(identifier: &str) -> Result<String, GrantError> {
    if valid_identifier(identifier) {
        Ok(format!("\"{identifier}\""))
    } else {
        Err(GrantError::InvalidIdentifier)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ROLE: &str = "\"reporting\"";

    fn sql() -> String {
        statements("\"neighborhood\"", ROLE, Vec::new()).join("\n")
    }

    fn names(columns: &[&str]) -> Vec<String> {
        columns.iter().map(|column| (*column).to_owned()).collect()
    }

    #[test]
    fn includes_read_only_grants_and_session_limits() {
        let sql = sql();
        assert!(sql.contains("GRANT CONNECT ON DATABASE \"neighborhood\" TO \"reporting\""));
        assert!(sql.contains("REVOKE SELECT ON ALL TABLES IN SCHEMA public FROM \"reporting\""));
        assert!(sql.contains("REVOKE ALL ON ALL TABLES IN SCHEMA auth FROM \"reporting\""));
        assert!(sql.contains("REVOKE CONNECT ON DATABASE \"neighborhood\" FROM PUBLIC"));
        assert!(!sql.contains("GRANT SELECT ON TABLES"));
        assert!(sql.contains("default_transaction_read_only = on"));
        assert!(sql.contains("statement_timeout = '30s'"));
        assert!(
            sql.contains(
                "REVOKE ALL ON FUNCTION pg_catalog.pg_sleep(double precision) FROM PUBLIC"
            )
        );
    }

    #[test]
    fn grants_only_non_omitted_columns() {
        let statement =
            select_grant("users", &names(&["id", "token"]), &["token"], ROLE).expect("valid");
        assert_eq!(
            statement,
            "GRANT SELECT (\"id\") ON public.\"users\" TO \"reporting\";"
        );
    }

    #[test]
    fn grants_full_table_when_nothing_is_omitted() {
        let statement = select_grant("teams", &names(&["id"]), &[], ROLE).expect("valid");
        assert_eq!(
            statement,
            "GRANT SELECT ON TABLE public.\"teams\" TO \"reporting\";"
        );
    }

    #[test]
    fn rejects_unknown_omitted_columns() {
        let error = select_grant("users", &names(&["id"]), &["token"], ROLE).expect_err("invalid");
        assert_eq!(
            error.to_string(),
            "database.readonly.unknown-omitted-column"
        );
    }

    #[test]
    fn rejects_omitting_every_column() {
        let error =
            select_grant("users", &names(&["token"]), &["token"], ROLE).expect_err("invalid");
        assert_eq!(error.to_string(), "database.readonly.no-selectable-columns");
    }

    #[test]
    fn rejects_invalid_identifiers() {
        let error = select_grant("bad-name", &names(&["id"]), &["id"], ROLE).expect_err("invalid");
        assert_eq!(error.to_string(), "database.readonly.invalid-identifier");
    }
}
