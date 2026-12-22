//! The rsauth adapter: the only module that names `rsauth` (a test below checks this), so a
//! library upgrade touches one place.
//!
//! - [`IdentityConfig`] reads rsauth's `AUTH_*` variables.
//! - [`Identity`] starts rsauth on the database, mounts its routes, and puts its guard in front
//!   of the application's `/api` routes.
//! - [`Caller`] turns the signed-in account into core's [`Actor`].
//! - [`Session`] lets a stream ask again who the caller is, long after the guard ran.
//! - [`Directory`] is core's `Accounts` port, through rsauth's service and never its tables.
//! - [`Keyrings`] is core's `KeyGroups` port, through rsauth's sharing service.

use std::sync::Arc;

use async_trait::async_trait;
use axum::extract::FromRequestParts;
use axum::http::header::AUTHORIZATION;
use axum::http::request::Parts;
use axum::routing::Router;
use neighborhood_core::{
    Account, Accounts, Actor, BoxError, DomainError, DomainResult, KeyGroups, Role,
};
use neighborhood_database::{DbPool, Env};
use neighborhood_middleware::{HttpError, method_not_allowed};
use rsauth::{AuthConfig, AuthService, AuthUser, GroupId, RsAuth, SharingService};
use utoipa_axum::router::OpenApiRouter;
use uuid::Uuid;

use crate::config::AppState;

const ENCRYPTION_KEY: &str = "AUTH_ENCRYPTION_KEY";
const VAULT: &str = "AUTH_VAULT";

/// rsauth's settings, from its `AUTH_*` variables (documented in `docs/env.md`).
#[derive(Clone, Debug)]
pub struct IdentityConfig(AuthConfig);

impl IdentityConfig {
    /// Fails with the name of every invalid variable. rsauth stores names in plain text without
    /// `AUTH_ENCRYPTION_KEY`, so the key is required here. The vault is always on: messages
    /// between neighbors need it (ADR-008).
    pub fn parse(env: &Env) -> Result<Self, Vec<&'static str>> {
        if env.get(ENCRYPTION_KEY).is_none() {
            return Err(vec![ENCRYPTION_KEY]);
        }
        let mut vars = env.vars().clone();
        vars.insert(VAULT.to_owned(), "true".to_owned());
        AuthConfig::parse(&vars)
            .map(Self)
            .map_err(|error| error.fields)
    }
}

/// A new OPAQUE server setup (`AUTH_OPAQUE_SETUP`), the root secret of password sign-in.
pub fn opaque_setup() -> String {
    rsauth::opaque::generate_setup()
}

/// rsauth, started on the application's pool. Cheap to clone.
#[derive(Clone, Debug)]
pub struct Identity(RsAuth);

impl Identity {
    /// Checks that the `auth` migrations are applied. While no account exists and
    /// `AUTH_SETUP_TOKEN` is unset, rsauth logs a setup token once.
    pub async fn start(pool: DbPool, config: &IdentityConfig) -> Result<Self, BoxError> {
        let auth = RsAuth::builder()
            .pool(pool)
            .config(config.0.clone())
            .build()
            .await?;
        Ok(Self(auth))
    }

    /// rsauth's routes (`/auth/*`, `/admin/users*`) and `routes` behind its guard, which answers
    /// `401` without a valid bearer token, also when the method is wrong.
    pub fn api<S>(&self, routes: OpenApiRouter<S>) -> OpenApiRouter<S>
    where
        S: Clone + Send + Sync + 'static,
    {
        let (routes, document): (Router<S>, _) = routes.split_for_parts();
        let guarded = routes
            .method_not_allowed_fallback(method_not_allowed)
            .layer(self.0.guard());
        self.0
            .router()
            .merge(OpenApiRouter::with_openapi(document).merge(guarded.into()))
    }

    /// Core's `Accounts` port.
    pub fn directory(&self) -> Directory {
        Directory(Arc::clone(self.0.service()))
    }

    /// Core's `KeyGroups` port.
    pub fn key_groups(&self) -> Keyrings {
        Keyrings(self.0.sharing().cloned())
    }

    /// What [`Session`] checks its token with.
    pub fn sessions(&self) -> Sessions {
        Sessions(Arc::clone(self.0.service()))
    }

    /// Deletes expired sessions and old sign-in failure records.
    pub async fn purge(&self) -> DomainResult<u64> {
        self.0
            .service()
            .purge()
            .await
            .map_err(|error| DomainError::internal("api.auth.purge.failed", error))
    }
}

/// The signed-in caller, for handlers behind the guard ([`Identity::api`]).
#[derive(Clone, Copy, Debug, Eq, PartialEq)]
pub struct Caller(pub Actor);

impl<S: Send + Sync> FromRequestParts<S> for Caller {
    type Rejection = HttpError;

    async fn from_request_parts(parts: &mut Parts, state: &S) -> Result<Self, Self::Rejection> {
        // The guard refuses everybody else first, so this fails only on a route mounted outside it.
        let user = AuthUser::from_request_parts(parts, state)
            .await
            .map_err(|_| DomainError::internal("api.auth.guard.missing", "no guard ran"))?;
        Ok(Self(Actor {
            user_id: user.user_id.as_uuid(),
            role: role(user.role),
        }))
    }
}

#[derive(Clone)]
pub struct Sessions(Arc<AuthService>);

/// The session a request came with, for an answer that outlives the guard's check.
pub struct Session {
    sessions: Sessions,
    token: String,
}

impl Session {
    /// The caller as they are now, `None` once the session or the account has ended.
    pub async fn caller(&self) -> Option<Actor> {
        let verified = self.sessions.0.verify(&self.token).await;
        if let Err(error) = &verified {
            tracing::debug!(error = %error, "api.auth.session.ended");
        }
        verified.ok().map(|principal| Actor {
            user_id: principal.user_id.as_uuid(),
            role: role(principal.role),
        })
    }
}

impl FromRequestParts<AppState> for Session {
    type Rejection = HttpError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let token = parts
            .headers
            .get(AUTHORIZATION)
            .and_then(|value| value.to_str().ok())
            .and_then(rsauth::bearer)
            .ok_or_else(|| DomainError::internal("api.auth.guard.missing", "no guard ran"))?;
        Ok(Self {
            sessions: state.sessions.clone(),
            token: token.to_owned(),
        })
    }
}

/// What rsauth's roles mean here. rsauth has no role for gate staff, so `manager` is theirs. A role
/// a later release adds gets no rights beyond a resident's until somebody decides about it here.
fn role(role: rsauth::Role) -> Role {
    match role {
        rsauth::Role::Administrator => Role::Administrator,
        rsauth::Role::Manager => Role::Gate,
        _ => Role::Resident,
    }
}

#[derive(Clone)]
pub struct Directory(Arc<AuthService>);

#[async_trait]
impl Accounts for Directory {
    async fn active(&self, ids: &[Uuid]) -> DomainResult<Vec<Account>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let ids: Vec<rsauth::UserId> = ids.iter().copied().map(rsauth::UserId::from).collect();
        let users = self
            .0
            .users(&ids)
            .await
            .map_err(|error| DomainError::internal("api.auth.accounts.failed", error))?;
        Ok(users
            .into_iter()
            .filter(rsauth::User::is_active)
            .map(|user| Account {
                id: user.id.as_uuid(),
                name: user.display_name.to_string(),
                role: role(user.role),
            })
            .collect())
    }
}

/// The sharing groups of rsauth.
#[derive(Clone)]
pub struct Keyrings(Option<Arc<SharingService>>);

#[async_trait]
impl KeyGroups for Keyrings {
    async fn key(&self, group_id: Uuid, people: [Uuid; 2]) -> DomainResult<Option<String>> {
        const FAILED: &str = "api.auth.key-group.failed";
        let failed = |error| DomainError::internal(FAILED, error);
        let sharing = self
            .0
            .as_ref()
            .ok_or_else(|| DomainError::internal(FAILED, "the vault is off"))?;
        let group = GroupId::from(group_id);
        let [first, second] = people.map(|id| sharing.membership(group, rsauth::UserId::from(id)));
        let (first, second) = tokio::try_join!(first, second).map_err(failed)?;
        Ok(first
            .and(second)
            .map(|membership| membership.kid.as_str().to_owned()))
    }
}

/// rsauth on in-memory fakes, for route tests without Postgres, and the client side of its
/// password sign-in (OPAQUE).
#[cfg(test)]
pub(crate) mod testing {
    use std::sync::Arc;

    use rsauth::base64url::{decode, encode};
    use rsauth::opaque::{Login, Registration, Server};
    use rsauth::testing::Fakes;
    use rsauth::{AuthConfig, EncryptionConfig, RsAuth};

    use crate::helpers::auth::{Identity, IdentityConfig};

    pub const SETUP_TOKEN: &str = "test-setup-token-0123456789";
    const OPAQUE_SETUP: &str = "opaque-v1:DWw2ywi8Dh-RJfqFNs_5RsxkbfyeQfn5uUZ6DPW3pkHGIpx6KDC6CMycZvafzNOKMm0cLNC9enf4uefaWHRcnVzp6m0XugmQTKiPo9eiXpGWtTxyqXb22LY1zFzRNIUBaLHB6pTEXh-qd-WVYYuuKi9K78YrnwDT9MRKZbpxPXs";
    const ENCRYPTION_KEY: &str = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8";

    pub fn config() -> IdentityConfig {
        IdentityConfig(
            AuthConfig::builder()
                .setup_token(SETUP_TOKEN)
                .vault(true)
                .opaque_setup(OPAQUE_SETUP)
                .encryption(EncryptionConfig::new(ENCRYPTION_KEY).expect("a valid key"))
                .build()
                .expect("valid auth config"),
        )
    }

    /// A password the client registers: the request, then the record for the server's answer.
    pub struct Registering(&'static str, Registration);

    impl Registering {
        pub fn start(password: &'static str) -> (Self, String) {
            let (client, request) = Registration::start(password).expect("a registration");
            (Self(password, client), encode(&request))
        }

        pub fn finish(self, response: &str) -> String {
            let response = decode(response).expect("base64url");
            let registered = self.1.finish(self.0, &response).expect("a record");
            encode(&registered.upload)
        }
    }

    /// A password the client signs in with: the request, then the proof for the server's answer.
    pub struct SigningIn(&'static str, Login);

    impl SigningIn {
        pub fn start(password: &'static str) -> (Self, String) {
            let (client, request) = Login::start(password).expect("a sign-in");
            (Self(password, client), encode(&request))
        }

        pub fn finish(self, response: &str) -> String {
            let response = decode(response).expect("base64url");
            let signed = self.1.finish(self.0, &response).expect("the password");
            encode(&signed.finalization)
        }
    }

    pub async fn identity() -> Identity {
        let mut ports = Fakes::new().ports();
        ports.opaque = Some(Arc::new(Server::new()));
        let auth = RsAuth::builder()
            .ports(ports)
            .config(config().0)
            .build()
            .await
            .expect("rsauth on fakes");
        Identity(auth)
    }
}

#[cfg(test)]
mod tests {
    use std::path::Path;

    use axum::http::{Request, StatusCode};
    use axum::response::IntoResponse;

    use super::*;

    #[test]
    fn managers_work_at_the_gate() {
        assert_eq!(role(rsauth::Role::Administrator), Role::Administrator);
        assert_eq!(role(rsauth::Role::Manager), Role::Gate);
        assert_eq!(role(rsauth::Role::User), Role::Resident);
    }

    #[tokio::test]
    async fn a_caller_without_a_guard_is_a_wiring_mistake() {
        let (mut parts, ()) = Request::new(()).into_parts();
        let error = Caller::from_request_parts(&mut parts, &())
            .await
            .expect_err("no guard ran");
        assert_eq!(
            error.into_response().status(),
            StatusCode::INTERNAL_SERVER_ERROR
        );
    }

    #[test]
    fn names_every_invalid_variable() {
        let env = Env::from([
            ("AUTH_ENCRYPTION_KEY", "short"),
            ("AUTH_SETUP_TOKEN", "short"),
            ("AUTH_OPAQUE_SETUP", "opaque-v1:short"),
        ]);
        let mut fields = IdentityConfig::parse(&env).expect_err("invalid");
        fields.sort_unstable();
        assert_eq!(
            fields,
            [
                "AUTH_ENCRYPTION_KEY",
                "AUTH_OPAQUE_SETUP",
                "AUTH_SETUP_TOKEN"
            ]
        );
    }

    #[test]
    fn no_other_module_names_rsauth() {
        fn visit(directory: &Path, offenders: &mut Vec<String>) {
            for entry in std::fs::read_dir(directory).expect("source directory") {
                let path = entry.expect("entry").path();
                if path.is_dir() {
                    visit(&path, offenders);
                } else if path.extension().is_some_and(|extension| extension == "rs")
                    && !path.ends_with("helpers/auth.rs")
                {
                    let source = std::fs::read_to_string(&path).expect("source file");
                    if source.contains("rsauth::") {
                        offenders.push(path.display().to_string());
                    }
                }
            }
        }
        let mut offenders = Vec::new();
        visit(
            &Path::new(env!("CARGO_MANIFEST_DIR")).join("src"),
            &mut offenders,
        );
        assert!(offenders.is_empty(), "{offenders:?}");
    }
}
