//! The rsauth adapter: the only module that names `rsauth` (a test below checks this), so a
//! library upgrade touches one place.
//!
//! - [`IdentityConfig`] reads rsauth's `AUTH_*` variables.
//! - [`Identity`] starts rsauth on the database, mounts its routes, and puts its guard in front
//!   of the application's `/api` routes.
//! - [`Caller`] turns the signed-in account into core's [`Actor`].
//! - [`Duties`] adds what the application knows about an account to rsauth's role.
//! - [`SessionId`] names the session of a request, for what ends with it.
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
    Account, Accounts, Actor, BoxError, DomainError, DomainResult, Duty, KeyGroups, Role,
    TeamRepository,
};
use neighborhood_database::{DbPool, Env};
use neighborhood_middleware::{HttpError, method_not_allowed};
use rsauth::{
    AuthConfig, AuthError, AuthMethod, AuthService, AuthUser, GroupId, Principal, RsAuth,
    SharingService,
};
use utoipa_axum::router::OpenApiRouter;
use uuid::Uuid;

use crate::config::AppState;

const ENCRYPTION_KEY: &str = "AUTH_ENCRYPTION_KEY";
const VAULT: &str = "AUTH_VAULT";

/// rsauth's settings, from its `AUTH_*` variables (documented in `docs/env.md`).
#[derive(Clone, Debug)]
pub struct IdentityConfig(AuthConfig);

impl IdentityConfig {
    /// Fails with the name of every variable that is invalid or has no effect. rsauth stores names in plain text without
    /// `AUTH_ENCRYPTION_KEY`, so the key is required here. The vault is always on: messages
    /// between neighbors need it (ADR-008).
    pub fn parse(env: &Env) -> Result<Self, Vec<String>> {
        if env.get(ENCRYPTION_KEY).is_none() {
            return Err(vec![ENCRYPTION_KEY.to_owned()]);
        }
        let mut vars = env.vars().clone();
        vars.insert(VAULT.to_owned(), "true".to_owned());
        AuthConfig::parse(&vars).map(Self).map_err(|error| {
            let invalid = error.fields.into_iter().map(str::to_owned);
            let ignored = error.ignored.into_iter().map(|ignored| ignored.name);
            invalid.chain(ignored).collect()
        })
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
    pub fn directory(&self, duties: Duties) -> Directory {
        Directory {
            accounts: Arc::clone(self.0.service()),
            duties,
        }
    }

    /// Core's `KeyGroups` port.
    pub fn key_groups(&self) -> Keyrings {
        Keyrings {
            accounts: Arc::clone(self.0.service()),
            sharing: self.0.sharing().cloned(),
        }
    }

    /// What [`Session`] checks its token with.
    pub fn sessions(&self, duties: Duties) -> Sessions {
        Sessions {
            accounts: Arc::clone(self.0.service()),
            duties,
        }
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

impl FromRequestParts<AppState> for Caller {
    type Rejection = HttpError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        // The guard refuses everybody else first, so this fails only on a route mounted outside it.
        let user = AuthUser::from_request_parts(parts, state)
            .await
            .map_err(|_| DomainError::internal("api.auth.guard.missing", "no guard ran"))?;
        let actor = state.duties.actor(user.user_id, user.role).await?;
        Ok(Self(actor))
    }
}

/// The id of the session a request came with.
#[derive(Clone, Copy, Debug)]
pub struct SessionId(pub Uuid);

impl FromRequestParts<AppState> for SessionId {
    type Rejection = HttpError;

    async fn from_request_parts(
        parts: &mut Parts,
        state: &AppState,
    ) -> Result<Self, Self::Rejection> {
        let user = AuthUser::from_request_parts(parts, state).await.ok();
        let id = user
            .and_then(|user| user.session_id)
            .ok_or_else(|| DomainError::internal("api.auth.guard.missing", "no guard ran"))?;
        Ok(Self(id.as_uuid()))
    }
}

/// Committee members and maintenance staff are ordinary accounts to rsauth.
#[derive(Clone)]
pub struct Duties(Arc<dyn TeamRepository>);

impl Duties {
    pub fn new(team: Arc<dyn TeamRepository>) -> Self {
        Self(team)
    }

    async fn actor(&self, user_id: rsauth::UserId, held: rsauth::Role) -> DomainResult<Actor> {
        let user_id = user_id.as_uuid();
        let role = role(held);
        let duties = match role {
            Role::Resident => self.0.duties(&[user_id]).await?,
            _ => Vec::new(),
        };
        Ok(Actor {
            user_id,
            role: with_duty(role, user_id, &duties),
        })
    }
}

/// A duty counts for ordinary accounts only: a role in rsauth goes first.
fn with_duty(role: Role, user_id: Uuid, duties: &[(Uuid, Duty)]) -> Role {
    if role != Role::Resident {
        return role;
    }
    match duties.iter().find(|(id, _)| *id == user_id) {
        Some((_, Duty::Committee)) => Role::Committee,
        Some((_, Duty::Maintenance)) => Role::Maintenance,
        None => Role::Resident,
    }
}

#[derive(Clone)]
pub struct Sessions {
    accounts: Arc<AuthService>,
    duties: Duties,
}

/// The session a request came with, for an answer that outlives the guard's check.
pub struct Session {
    sessions: Sessions,
    token: String,
}

impl Session {
    /// The caller as they are now, `None` once the session or the account has ended.
    pub async fn caller(&self) -> Option<Actor> {
        let principal = match self.sessions.accounts.verify(&self.token).await {
            Ok(principal) => principal,
            Err(error) => {
                tracing::debug!(error = %error, "api.auth.session.ended");
                return None;
            }
        };
        let actor = self
            .sessions
            .duties
            .actor(principal.user_id, principal.role);
        actor
            .await
            .inspect_err(|error| tracing::warn!(error = %error, "api.auth.duties.failed"))
            .ok()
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
pub struct Directory {
    accounts: Arc<AuthService>,
    duties: Duties,
}

#[async_trait]
impl Accounts for Directory {
    async fn active(&self, ids: &[Uuid]) -> DomainResult<Vec<Account>> {
        if ids.is_empty() {
            return Ok(Vec::new());
        }
        let users: Vec<rsauth::UserId> = ids.iter().copied().map(rsauth::UserId::from).collect();
        let users = async {
            self.accounts
                .users(&users)
                .await
                .map_err(|error| DomainError::internal("api.auth.accounts.failed", error))
        };
        let (users, duties) = tokio::try_join!(users, self.duties.0.duties(ids))?;
        Ok(users
            .into_iter()
            .filter(rsauth::User::is_active)
            .map(|user| Account {
                id: user.id.as_uuid(),
                name: user.display_name.to_string(),
                role: with_duty(role(user.role), user.id.as_uuid(), &duties),
            })
            .collect())
    }
}

/// The sharing groups of rsauth.
#[derive(Clone)]
pub struct Keyrings {
    accounts: Arc<AuthService>,
    sharing: Option<Arc<SharingService>>,
}

#[async_trait]
impl KeyGroups for Keyrings {
    async fn key(
        &self,
        group_id: Uuid,
        sender: Uuid,
        recipient: Uuid,
    ) -> DomainResult<Option<String>> {
        const FAILED: &str = "api.auth.key-group.failed";
        let failed = |error| DomainError::internal(FAILED, error);
        let sharing = self
            .sharing
            .as_ref()
            .ok_or_else(|| DomainError::internal(FAILED, "the vault is off"))?;
        let Some(user) = self.accounts.user(sender.into()).await.map_err(failed)? else {
            return Ok(None);
        };
        // `membership` does not tell an invitation from somebody who left, so this reads the group
        // as the sender sees it.
        let sender = Principal::external(user.id, user.username, user.role, AuthMethod::Password);
        let group = match sharing.group(&sender, GroupId::from(group_id), None).await {
            Ok(view) => view.group,
            Err(AuthError::NotFound { .. }) => return Ok(None),
            Err(error) => return Err(failed(error)),
        };
        let writes = group
            .member(sender.user_id)
            .is_some_and(|member| member.accepted);
        let reads = group.member(recipient.into()).is_some();
        Ok((writes && reads).then(|| group.kid.as_str().to_owned()))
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
    use rsauth::{AuthConfig, EncryptionConfig, RsAuth, bind_to_server};

    use crate::helpers::auth::{Identity, IdentityConfig};

    /// The address people reach the test server at, which sign-ins are made for.
    const SERVER: &str = "https://api.example.com";
    pub const SETUP_TOKEN: &str = "test-setup-token-0123456789";
    const OPAQUE_SETUP: &str = "opaque-v1:DWw2ywi8Dh-RJfqFNs_5RsxkbfyeQfn5uUZ6DPW3pkHGIpx6KDC6CMycZvafzNOKMm0cLNC9enf4uefaWHRcnVzp6m0XugmQTKiPo9eiXpGWtTxyqXb22LY1zFzRNIUBaLHB6pTEXh-qd-WVYYuuKi9K78YrnwDT9MRKZbpxPXs";
    const ENCRYPTION_KEY: &str = "AAECAwQFBgcICQoLDA0ODxAREhMUFRYXGBkaGxwdHh8";

    pub fn config() -> IdentityConfig {
        IdentityConfig(
            AuthConfig::builder()
                .public_url(SERVER)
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

    /// A password the client signs in with: the request, then the proofs for the server's answer.
    pub struct SigningIn(&'static str, Login);

    impl SigningIn {
        pub fn start(password: &'static str) -> (Self, String) {
            let (client, request) = Login::start(password).expect("a sign-in");
            (Self(password, client), encode(&request))
        }

        /// The finalization, and the proof that the sign-in is for this server.
        pub fn finish(self, response: &str) -> (String, String) {
            let response = decode(response).expect("base64url");
            let signed = self.1.finish(self.0, &response).expect("the password");
            let session_key = encode(&signed.session_key);
            (
                encode(&signed.finalization),
                bind_to_server(SERVER, &session_key),
            )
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
    use crate::helpers::auth::testing::identity;
    use crate::helpers::testing::{config, offline};

    #[test]
    fn managers_work_at_the_gate() {
        assert_eq!(role(rsauth::Role::Administrator), Role::Administrator);
        assert_eq!(role(rsauth::Role::Manager), Role::Gate);
        assert_eq!(role(rsauth::Role::User), Role::Resident);
    }

    #[tokio::test]
    async fn a_caller_without_a_guard_is_a_wiring_mistake() {
        let (mut parts, ()) = Request::new(()).into_parts();
        let state = offline(&config(), &identity().await);
        let error = Caller::from_request_parts(&mut parts, &state)
            .await
            .expect_err("no guard ran");
        assert_eq!(
            error.into_response().status(),
            StatusCode::INTERNAL_SERVER_ERROR
        );
    }

    #[test]
    fn names_every_variable_that_is_invalid_or_does_nothing() {
        let env = Env::from([
            ("AUTH_ENCRYPTION_KEY", "short"),
            ("AUTH_SETUP_TOKEN", "short"),
            ("AUTH_OPAQUE_SETUP", "opaque-v1:short"),
            ("AUTH_OIDC_ISSUER", "https://id.example.com"),
        ]);
        let mut fields = IdentityConfig::parse(&env).expect_err("invalid");
        fields.sort_unstable();
        assert_eq!(
            fields,
            [
                "AUTH_ENCRYPTION_KEY",
                "AUTH_OIDC_ISSUER",
                "AUTH_OPAQUE_SETUP",
                "AUTH_PUBLIC_URL",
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
