//! HTTP adapter: builds the axum app from its dependencies.
//!
//! The server gets its dependencies from [`helpers::bootstrap::ApiContext::create`].
//! Route handlers never wire services themselves.

pub mod config;
pub mod helpers;
pub mod routes;

use axum::Router;
use axum::middleware::from_fn;
use neighborhood_middleware::{
    CorsOptions, catch_panics, cors, deadline, method_not_allowed, not_found, request_id,
    request_logger, security_headers,
};

pub use crate::config::{AppConfig, AppState};
use crate::helpers::auth::Identity;

pub struct AppDependencies {
    pub config: AppConfig,
    pub state: AppState,
    pub identity: Identity,
}

pub fn create_app(dependencies: AppDependencies) -> Router {
    let AppDependencies {
        config,
        state,
        identity,
    } = dependencies;

    let cors_options = CorsOptions {
        allow_localhost: config.environment.is_local(),
        allowed_origins: config.cors_allowed_origins,
    };

    let (router, openapi) = routes::router(&identity).split_for_parts();
    // The docs exist only in `local` and need no token there.
    #[cfg(feature = "docs")]
    let router = if config.environment.is_local() {
        router.merge(routes::docs::router(openapi))
    } else {
        router
    };
    #[cfg(not(feature = "docs"))]
    drop(openapi);

    // `layer` wraps everything added before it, so the last layer is the outermost. The request
    // id runs outside rsauth's routes and guard, so their error bodies echo it too.
    router
        .method_not_allowed_fallback(method_not_allowed)
        .fallback(not_found)
        .layer(from_fn(deadline))
        .layer(catch_panics())
        .layer(from_fn(request_logger))
        .layer(from_fn(request_id))
        .layer(from_fn(security_headers))
        .layer(cors(cors_options))
        .with_state(state)
}
