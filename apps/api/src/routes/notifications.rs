//! What the caller is told about.

use axum::extract::State;
use axum::http::StatusCode;
use neighborhood_contracts::{ListResponse, NotificationResponse, ReadNotificationsRequest};
use neighborhood_middleware::{HttpError, JsonBody, QueryParams};
use serde::Deserialize;
use utoipa::IntoParams;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::config::AppState;
use crate::helpers::auth::Caller;
use crate::routes::convert::{self, List, page};
use crate::routes::input::{Failures, Page};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(list))
        .routes(routes!(read))
}

#[derive(Clone, Copy, Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct NotificationsFilter {
    /// Only those not read yet.
    #[serde(default)]
    unread: bool,
}

#[utoipa::path(
    get,
    path = "/notifications",
    operation_id = "notifications_list",
    tag = "notifications",
    security(("bearerAuth" = [])),
    params(NotificationsFilter, Page),
    responses((status = OK, description = "Notifications, the newest first", body = ListResponse<NotificationResponse>), Failures)
)]
pub async fn list(
    State(state): State<AppState>,
    Caller(caller): Caller,
    QueryParams(filter): QueryParams<NotificationsFilter>,
    QueryParams(paging): QueryParams<Page>,
) -> Result<List<NotificationResponse>, HttpError> {
    let found = state
        .notifications
        .list(&caller, filter.unread, paging.options()?)
        .await?;
    Ok(page(found, convert::notification))
}

#[utoipa::path(
    post,
    path = "/notifications/read",
    operation_id = "notifications_read",
    tag = "notifications",
    security(("bearerAuth" = [])),
    request_body = ReadNotificationsRequest,
    responses((status = NO_CONTENT, description = "They are read"), Failures)
)]
pub async fn read(
    State(state): State<AppState>,
    Caller(caller): Caller,
    JsonBody(body): JsonBody<ReadNotificationsRequest>,
) -> Result<StatusCode, HttpError> {
    state
        .notifications
        .read(&caller, body.ids.as_deref())
        .await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use neighborhood_database::DbPool;
    use serde_json::json;

    use crate::helpers::testing::{Community, id};

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn people_read_only_their_own(db: DbPool) {
        let c = Community::new(db).await;
        let body = json!({ "title": "Water", "body": "Off on Friday." });
        for _ in 0..2 {
            c.post(&c.admin, "/api/posts", body.clone())
                .await
                .data(StatusCode::CREATED);
        }
        let mine = c.get(&c.asha, "/api/notifications").await.items();
        assert_eq!(mine.len(), 2);
        let read = |ids: serde_json::Value| json!({ "ids": ids });
        let other = c.post(
            &c.ravi,
            "/api/notifications/read",
            read(json!([id(&mine[0])])),
        );
        assert_eq!(other.await.status, StatusCode::NO_CONTENT);
        assert_eq!(c.told(&c.asha).await.len(), 2);
        let one = c.post(
            &c.asha,
            "/api/notifications/read",
            read(json!([id(&mine[0])])),
        );
        assert_eq!(one.await.status, StatusCode::NO_CONTENT);
        assert_eq!(c.told(&c.asha).await.len(), 1);
        c.post(&c.asha, "/api/notifications/read", json!({})).await;
        assert!(c.told(&c.asha).await.is_empty());
        assert_eq!(c.told(&c.ravi).await.len(), 2);
    }
}
