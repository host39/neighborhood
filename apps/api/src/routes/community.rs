//! Neighbors, contact settings, messages and posts.

use axum::extract::State;
use axum::http::StatusCode;
use neighborhood_contracts::{
    ContactSettingsResponse, ConversationResponse, CreatePostRequest, DetailsResponse,
    ListResponse, MessageResponse, NeighborResponse, PostResponse, SendMessageRequest,
    UpdateContactSettingsRequest,
};
use neighborhood_core::{SettingsChange, Tie};
use neighborhood_middleware::{HttpError, JsonBody, PathParams, QueryParams};
use serde::Deserialize;
use utoipa::IntoParams;
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;
use uuid::Uuid;

use crate::config::AppState;
use crate::helpers::auth::Caller;
use crate::routes::convert::{self, Details, List, details, page};
use crate::routes::input::{Failures, Page};

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new()
        .routes(routes!(settings, update_settings))
        .routes(routes!(neighbors))
        .routes(routes!(block, unblock))
        .routes(routes!(follow, unfollow))
        .routes(routes!(conversations))
        .routes(routes!(messages, send))
        .routes(routes!(read_messages))
        .routes(routes!(posts, publish))
        .routes(routes!(delete_post))
}

#[derive(Clone, Debug, Deserialize, IntoParams)]
#[into_params(parameter_in = Query)]
pub struct Search {
    /// A part of a name or of a household's label.
    q: Option<String>,
}

#[utoipa::path(
    get,
    path = "/settings",
    operation_id = "community_settings",
    tag = "community",
    security(("bearerAuth" = [])),
    responses((status = OK, description = "The caller's settings", body = DetailsResponse<ContactSettingsResponse>), Failures)
)]
pub async fn settings(
    State(state): State<AppState>,
    Caller(caller): Caller,
) -> Result<Details<ContactSettingsResponse>, HttpError> {
    let settings = state.community.settings(&caller).await?;
    Ok(details(convert::contact_settings(settings)))
}

#[utoipa::path(
    patch,
    path = "/settings",
    operation_id = "community_update_settings",
    tag = "community",
    security(("bearerAuth" = [])),
    request_body = UpdateContactSettingsRequest,
    responses((status = OK, description = "The changed settings", body = DetailsResponse<ContactSettingsResponse>), Failures)
)]
pub async fn update_settings(
    State(state): State<AppState>,
    Caller(caller): Caller,
    JsonBody(body): JsonBody<UpdateContactSettingsRequest>,
) -> Result<Details<ContactSettingsResponse>, HttpError> {
    let change = SettingsChange {
        messages: body.messages,
        calls: body.calls,
        announcements: body.announcements,
        tickets: body.tickets,
        phone: body.phone,
    };
    let settings = state.community.update_settings(&caller, change).await?;
    Ok(details(convert::contact_settings(settings)))
}

#[utoipa::path(
    get,
    path = "/directory",
    operation_id = "community_neighbors",
    tag = "community",
    security(("bearerAuth" = [])),
    params(Search, Page),
    responses((status = OK, description = "Residents by name", body = ListResponse<NeighborResponse>), Failures)
)]
pub async fn neighbors(
    State(state): State<AppState>,
    Caller(caller): Caller,
    QueryParams(search): QueryParams<Search>,
    QueryParams(paging): QueryParams<Page>,
) -> Result<List<NeighborResponse>, HttpError> {
    let found = state
        .community
        .neighbors(&caller, search.q.as_deref(), paging.options()?)
        .await?;
    Ok(page(found, convert::neighbor))
}

/// Neither can write to the other or see their phone number or posts. They are not told.
#[utoipa::path(
    put,
    path = "/directory/{user_id}/block",
    operation_id = "community_block",
    tag = "community",
    security(("bearerAuth" = [])),
    params(("user_id" = Uuid, Path)),
    responses((status = NO_CONTENT, description = "The neighbor is blocked"), Failures)
)]
pub async fn block(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(user_id): PathParams<Uuid>,
) -> Result<StatusCode, HttpError> {
    state.community.tie(&caller, user_id, Tie::Block).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete,
    path = "/directory/{user_id}/block",
    operation_id = "community_unblock",
    tag = "community",
    security(("bearerAuth" = [])),
    params(("user_id" = Uuid, Path)),
    responses((status = NO_CONTENT, description = "The neighbor is not blocked"), Failures)
)]
pub async fn unblock(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(user_id): PathParams<Uuid>,
) -> Result<StatusCode, HttpError> {
    state.community.untie(&caller, user_id, Tie::Block).await?;
    Ok(StatusCode::NO_CONTENT)
}

/// The caller is told about the neighbor's posts.
#[utoipa::path(
    put,
    path = "/directory/{user_id}/follow",
    operation_id = "community_follow",
    tag = "community",
    security(("bearerAuth" = [])),
    params(("user_id" = Uuid, Path)),
    responses((status = NO_CONTENT, description = "The caller follows the neighbor"), Failures)
)]
pub async fn follow(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(user_id): PathParams<Uuid>,
) -> Result<StatusCode, HttpError> {
    state.community.tie(&caller, user_id, Tie::Follow).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    delete,
    path = "/directory/{user_id}/follow",
    operation_id = "community_unfollow",
    tag = "community",
    security(("bearerAuth" = [])),
    params(("user_id" = Uuid, Path)),
    responses((status = NO_CONTENT, description = "The caller does not follow the neighbor"), Failures)
)]
pub async fn unfollow(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(user_id): PathParams<Uuid>,
) -> Result<StatusCode, HttpError> {
    state.community.untie(&caller, user_id, Tie::Follow).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/conversations",
    operation_id = "community_conversations",
    tag = "community",
    security(("bearerAuth" = [])),
    params(Page),
    responses((status = OK, description = "Conversations, the last active first", body = ListResponse<ConversationResponse>), Failures)
)]
pub async fn conversations(
    State(state): State<AppState>,
    Caller(caller): Caller,
    QueryParams(paging): QueryParams<Page>,
) -> Result<List<ConversationResponse>, HttpError> {
    let found = state
        .community
        .conversations(&caller, paging.options()?)
        .await?;
    Ok(page(found, convert::conversation))
}

#[utoipa::path(
    get,
    path = "/conversations/{user_id}",
    operation_id = "community_messages",
    tag = "community",
    security(("bearerAuth" = [])),
    params(("user_id" = Uuid, Path), Page),
    responses((status = OK, description = "Messages with this neighbor, the newest first", body = ListResponse<MessageResponse>), Failures)
)]
pub async fn messages(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(user_id): PathParams<Uuid>,
    QueryParams(paging): QueryParams<Page>,
) -> Result<List<MessageResponse>, HttpError> {
    let found = state
        .community
        .messages(&caller, user_id, paging.options()?)
        .await?;
    Ok(page(found, convert::message))
}

/// Refused when either side blocked the other or turned messages off.
#[utoipa::path(
    post,
    path = "/conversations/{user_id}",
    operation_id = "community_send",
    tag = "community",
    security(("bearerAuth" = [])),
    params(("user_id" = Uuid, Path)),
    request_body = SendMessageRequest,
    responses((status = CREATED, description = "The sent message", body = DetailsResponse<MessageResponse>), Failures)
)]
pub async fn send(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(user_id): PathParams<Uuid>,
    JsonBody(body): JsonBody<SendMessageRequest>,
) -> Result<(StatusCode, Details<MessageResponse>), HttpError> {
    let message = state.community.send(&caller, user_id, &body.body).await?;
    Ok((StatusCode::CREATED, details(convert::message(message))))
}

#[utoipa::path(
    post,
    path = "/conversations/{user_id}/read",
    operation_id = "community_read_messages",
    tag = "community",
    security(("bearerAuth" = [])),
    params(("user_id" = Uuid, Path)),
    responses((status = NO_CONTENT, description = "Their messages are read"), Failures)
)]
pub async fn read_messages(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(user_id): PathParams<Uuid>,
) -> Result<StatusCode, HttpError> {
    state.community.read_messages(&caller, user_id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[utoipa::path(
    get,
    path = "/posts",
    operation_id = "community_posts",
    tag = "community",
    security(("bearerAuth" = [])),
    params(Page),
    responses((status = OK, description = "Posts, the newest first", body = ListResponse<PostResponse>), Failures)
)]
pub async fn posts(
    State(state): State<AppState>,
    Caller(caller): Caller,
    QueryParams(paging): QueryParams<Page>,
) -> Result<List<PostResponse>, HttpError> {
    let found = state
        .community
        .posts(&caller, None, paging.options()?)
        .await?;
    Ok(page(found, convert::post))
}

/// An announcement tells everybody who did not turn announcements off, a neighbor's post only
/// those who follow them.
#[utoipa::path(
    post,
    path = "/posts",
    operation_id = "community_publish",
    tag = "community",
    security(("bearerAuth" = [])),
    request_body = CreatePostRequest,
    responses((status = CREATED, description = "The new post", body = DetailsResponse<PostResponse>), Failures)
)]
pub async fn publish(
    State(state): State<AppState>,
    Caller(caller): Caller,
    JsonBody(body): JsonBody<CreatePostRequest>,
) -> Result<(StatusCode, Details<PostResponse>), HttpError> {
    let post = state
        .community
        .publish(&caller, &body.title, &body.body, body.announcement)
        .await?;
    Ok((StatusCode::CREATED, details(convert::post(post))))
}

/// Its author, or an administrator.
#[utoipa::path(
    delete,
    path = "/posts/{id}",
    operation_id = "community_delete_post",
    tag = "community",
    security(("bearerAuth" = [])),
    params(("id" = Uuid, Path)),
    responses((status = NO_CONTENT, description = "The post is gone"), Failures)
)]
pub async fn delete_post(
    State(state): State<AppState>,
    Caller(caller): Caller,
    PathParams(id): PathParams<Uuid>,
) -> Result<StatusCode, HttpError> {
    state.community.delete_post(&caller, id).await?;
    Ok(StatusCode::NO_CONTENT)
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use neighborhood_database::DbPool;
    use serde_json::{Value, json};

    use crate::helpers::testing::{Community, Person, id, text};

    /// The one neighbor `viewer` finds for this search.
    async fn neighbor(c: &Community, viewer: &Person, search: &str) -> Option<Value> {
        let uri = format!("/api/directory?q={search}");
        let mut found = c.get(viewer, &uri).await.items();
        assert!(found.len() < 2, "{found:?}");
        found.pop()
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn neighbors_see_what_each_other_shows(db: DbPool) {
        let c = Community::new(db).await;
        let phone = json!({ "phone": "+91 98765 43210" });
        c.patch(&c.ravi, "/api/settings", phone)
            .await
            .data(StatusCode::OK);
        let ravi = neighbor(&c, &c.asha, "b-2").await.expect("Ravi");
        assert_eq!(ravi["name"], "ravi");
        assert_eq!(ravi["households"], json!(["B-202"]));
        assert_eq!(ravi["phone"], json!(null));
        c.patch(&c.ravi, "/api/settings", json!({ "calls": true }))
            .await
            .data(StatusCode::OK);
        let ravi = neighbor(&c, &c.asha, "RAV").await.expect("Ravi");
        assert_eq!(ravi["phone"], "+91 98765 43210");

        let everybody = c.get(&c.asha, "/api/directory").await.items();
        let names: Vec<String> = everybody.iter().map(|one| text(one, "name")).collect();
        assert_eq!(names, ["arun", "ravi"]);
        c.get(&c.gate, "/api/directory")
            .await
            .refused(StatusCode::FORBIDDEN, "FORBIDDEN");
        c.patch(&c.ravi, "/api/settings", json!({ "phone": "call me" }))
            .await
            .refused(StatusCode::BAD_REQUEST, "VALIDATION_ERROR");
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn messages_reach_only_their_two_people(db: DbPool) {
        let c = Community::new(db).await;
        let to_ravi = format!("/api/conversations/{}", c.ravi.id);
        let to_asha = format!("/api/conversations/{}", c.asha.id);
        let sent = c
            .post(&c.asha, &to_ravi, json!({ "body": "The key is outside" }))
            .await
            .data(StatusCode::CREATED);
        assert_eq!(sent["body"], "The key is outside");
        c.post(&c.asha, &to_ravi, json!({ "body": " " }))
            .await
            .refused(StatusCode::BAD_REQUEST, "VALIDATION_ERROR");

        let talks = c.get(&c.ravi, "/api/conversations").await.items();
        assert_eq!(talks.len(), 1);
        assert_eq!(talks[0]["name"], "asha");
        assert_eq!(talks[0]["unread"], 1);
        assert_eq!(talks[0]["last"]["body"], "The key is outside");
        c.post(&c.ravi, &to_asha, json!({ "body": "Thank you" }))
            .await
            .data(StatusCode::CREATED);

        let read = c.post(&c.ravi, &format!("{to_asha}/read"), json!({})).await;
        assert_eq!(read.status, StatusCode::NO_CONTENT);
        for (person, uri) in [(&c.asha, &to_ravi), (&c.ravi, &to_asha)] {
            let messages = c.get(person, uri).await.items();
            let bodies: Vec<_> = messages.iter().map(|message| &message["body"]).collect();
            assert_eq!(bodies, ["Thank you", "The key is outside"]);
            assert_eq!(messages[0]["senderId"], json!(c.ravi.id));
            assert!(messages[1]["readAt"].is_string());
        }
        for other in [&c.ravi, &c.asha] {
            let uri = format!("/api/conversations/{}", other.id);
            assert!(c.get(&c.arun, &uri).await.items().is_empty());
        }

        let nobody = format!("/api/conversations/{}", c.newcomer.id);
        c.post(&c.asha, &nobody, json!({ "body": "Hello" }))
            .await
            .refused(StatusCode::NOT_FOUND, "ENTITY_NOT_FOUND");
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn blocks_and_settings_stop_messages_both_ways(db: DbPool) {
        let c = Community::new(db).await;
        let to_ravi = format!("/api/conversations/{}", c.ravi.id);
        let to_asha = format!("/api/conversations/{}", c.asha.id);
        let hello = || json!({ "body": "Hello" });
        let follow = format!("/api/directory/{}/follow", c.asha.id);
        c.put(&c.ravi, &follow, None).await;
        let block = format!("/api/directory/{}/block", c.ravi.id);
        assert_eq!(
            c.put(&c.asha, &block, None).await.status,
            StatusCode::NO_CONTENT
        );
        c.post(&c.ravi, &to_asha, hello())
            .await
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "MESSAGES_REFUSED");
        c.post(&c.asha, &to_ravi, hello())
            .await
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "NEIGHBOR_BLOCKED");
        c.put(&c.ravi, &follow, None)
            .await
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "NEIGHBOR_BLOCKED");
        let asha = neighbor(&c, &c.ravi, "asha").await.expect("Asha");
        assert_eq!(asha["acceptsMessages"], false);
        assert_eq!(asha["followed"], false);
        assert_eq!(asha["blocked"], false);

        c.delete(&c.asha, &block).await;
        c.patch(&c.ravi, "/api/settings", json!({ "messages": false }))
            .await
            .data(StatusCode::OK);
        c.post(&c.asha, &to_ravi, hello())
            .await
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "MESSAGES_REFUSED");
        c.post(&c.ravi, &to_asha, hello())
            .await
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "MESSAGES_OFF");
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn nobody_floods_a_neighbor(db: DbPool) {
        let c = Community::new(db).await;
        let uri = format!("/api/conversations/{}", c.ravi.id);
        let hello = || json!({ "body": "Hello" });
        for _ in 0..20 {
            c.post(&c.asha, &uri, hello())
                .await
                .data(StatusCode::CREATED);
        }
        c.post(&c.asha, &uri, hello())
            .await
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "MESSAGES_TOO_FAST");
        c.clock.advance(1);
        c.post(&c.asha, &uri, hello())
            .await
            .data(StatusCode::CREATED);
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn announcements_tell_everybody_who_wants_them(db: DbPool) {
        let c = Community::new(db).await;
        c.patch(&c.ravi, "/api/settings", json!({ "announcements": false }))
            .await
            .data(StatusCode::OK);
        let body = json!({ "title": "Water", "body": "Off on Friday." });
        let post = c.post(&c.admin, "/api/posts", body.clone()).await;
        assert_eq!(post.data(StatusCode::CREATED)["announcement"], true);
        assert_eq!(c.told(&c.asha).await, ["announcement"]);
        assert!(c.told(&c.ravi).await.is_empty());
        assert!(c.told(&c.newcomer).await.is_empty());
        assert_eq!(c.get(&c.ravi, "/api/posts").await.items().len(), 1);

        let forged = json!({ "title": "Water", "body": "Off.", "announcement": true });
        c.post(&c.asha, "/api/posts", forged)
            .await
            .refused(StatusCode::FORBIDDEN, "FORBIDDEN");
        c.post(&c.gate, "/api/posts", body)
            .await
            .refused(StatusCode::FORBIDDEN, "FORBIDDEN");
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn posts_tell_followers_and_stay_away_from_the_blocked(db: DbPool) {
        let c = Community::new(db).await;
        let follow = format!("/api/directory/{}/follow", c.asha.id);
        c.put(&c.arun, &follow, None).await;
        let body = json!({ "title": "Sofa", "body": "Free to a good home." });
        let post = c.post(&c.asha, "/api/posts", body).await;
        let post = post.data(StatusCode::CREATED);
        assert_eq!(post["authorName"], "asha");
        assert_eq!(c.told(&c.arun).await, ["post"]);
        assert!(c.told(&c.ravi).await.is_empty());
        assert_eq!(c.get(&c.ravi, "/api/posts").await.items().len(), 1);

        let block = format!("/api/directory/{}/block", c.asha.id);
        c.put(&c.ravi, &block, None).await;
        assert!(c.get(&c.ravi, "/api/posts").await.items().is_empty());

        let uri = format!("/api/posts/{}", id(&post));
        c.delete(&c.arun, &uri)
            .await
            .refused(StatusCode::FORBIDDEN, "FORBIDDEN");
        let gone = c.delete(&c.admin, &uri).await;
        assert_eq!(gone.status, StatusCode::NO_CONTENT);
        assert!(c.told(&c.arun).await.is_empty());
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn a_deleted_account_takes_its_words_along(db: DbPool) {
        let c = Community::new(db).await;
        let to_asha = format!("/api/conversations/{}", c.asha.id);
        c.post(&c.ravi, &to_asha, json!({ "body": "Hello" }))
            .await
            .data(StatusCode::CREATED);
        let body = json!({ "title": "Sofa", "body": "Free." });
        c.post(&c.ravi, "/api/posts", body)
            .await
            .data(StatusCode::CREATED);
        let account = format!("/api/admin/users/{}", c.ravi.id);
        let gone = c.delete(&c.admin, &account).await;
        assert_eq!(gone.status, StatusCode::NO_CONTENT, "{}", gone.body);
        assert!(
            c.get(&c.asha, "/api/conversations")
                .await
                .items()
                .is_empty()
        );
        let posts = c.get(&c.asha, "/api/posts").await.items();
        assert_eq!(posts[0]["authorId"], json!(null));
        assert_eq!(posts[0]["authorName"], json!(null));
    }
}
