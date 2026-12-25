//! Neighbors, contact settings, messages and posts.

use axum::extract::State;
use axum::http::StatusCode;
use neighborhood_contracts::{
    ContactSettingsResponse, ConversationResponse, CreatePostRequest, DetailsResponse,
    ListResponse, MessageResponse, NeighborResponse, PostResponse, SendMessageRequest,
    UpdateContactSettingsRequest,
};
use neighborhood_core::{SealedMessage, SettingsChange, Tie};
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

/// The text is encrypted on the sender's device. Refused when either side blocked the other or
/// turned messages off, and with `MESSAGE_KEY_REPLACED` when the key is not the current one of a
/// group that both are in.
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
    let content = SealedMessage {
        id: body.id,
        group_id: body.group_id,
        kid: body.kid,
        sealed: body.sealed,
    };
    let message = state.community.send(&caller, user_id, content).await?;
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
    use uuid::Uuid;

    use crate::helpers::testing::{Community, Device, Person, id, text};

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
        let c = Community::new(db.clone()).await;
        let to_ravi = format!("/api/conversations/{}", c.ravi.id);
        let to_asha = format!("/api/conversations/{}", c.asha.id);
        let mut asha = Device::first(&c, &c.asha).await;
        let mut ravi = Device::first(&c, &c.ravi).await;
        let group = asha.talk_to(&c, &c.asha, &c.ravi).await;
        let hello = asha.seal(&group, &c.ravi, "The spare key is under the mat");
        c.post(&c.asha, &to_ravi, hello.clone())
            .await
            .data(StatusCode::CREATED);
        c.post(&c.asha, &to_ravi, hello)
            .await
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "MESSAGE_SENT");

        let talks = c.get(&c.ravi, "/api/conversations").await.items();
        assert_eq!(talks.len(), 1);
        assert_eq!(talks[0]["name"], "asha");
        assert_eq!(talks[0]["unread"], 1);
        let unknown = ravi.open(&c, &c.ravi, &group).await.expect_err("unknown");
        assert_eq!(unknown.code(), "KEY_UNKNOWN");
        let key = Device::key(&c, &c.ravi, &c.asha).await;
        let asha_id = c.asha.id.to_string();
        assert_eq!(
            ravi.people.code(&asha_id, &key).expect("a code"),
            asha.people.own_code().expect("a code"),
        );
        ravi.people.accept(&asha_id, &key, true).expect("accepted");
        ravi.open(&c, &c.ravi, &group).await.expect("opened");
        ravi.save(&c, &c.ravi).await;
        let text = ravi.unseal(&talks[0]["last"]).expect("readable");
        assert_eq!(text, "The spare key is under the mat");
        assert!(ravi.people.fits(&group, &asha_id, &key).expect("a key"));
        // Reading takes no answer to the invitation, and writing does.
        c.post(&c.ravi, &to_asha, ravi.seal(&group, &c.asha, "Hello"))
            .await
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "MESSAGE_KEY_REPLACED");
        Device::accept(&c, &c.ravi, &group).await;
        c.post(&c.ravi, &to_asha, ravi.seal(&group, &c.asha, "Thank you"))
            .await
            .data(StatusCode::CREATED);

        let read = c.post(&c.ravi, &format!("{to_asha}/read"), json!({})).await;
        assert_eq!(read.status, StatusCode::NO_CONTENT);
        // A device that only knows the recovery key reads both sides.
        for (first, person, uri) in [(&asha, &c.asha, &to_ravi), (&ravi, &c.ravi, &to_asha)] {
            let mut second = first.second(&c, person).await;
            second.open(&c, person, &group).await.expect("opened");
            let messages = c.get(person, uri).await.items();
            let texts: Vec<_> = messages
                .iter()
                .map(|message| second.unseal(message).expect("readable"))
                .collect();
            assert_eq!(texts, ["Thank you", "The spare key is under the mat"]);
            assert!(messages[1]["readAt"].is_string());
            // The server cannot say that somebody else wrote it.
            let mut turned = messages[0].clone();
            turned["senderId"] = messages[0]["recipientId"].clone();
            turned["recipientId"] = messages[0]["senderId"].clone();
            assert!(second.unseal(&turned).is_err());
        }
        for other in [&c.ravi, &c.asha] {
            let uri = format!("/api/conversations/{}", other.id);
            assert!(c.get(&c.arun, &uri).await.items().is_empty());
        }
        let rows: Vec<String> = sqlx::query_scalar("SELECT messages::text FROM messages")
            .fetch_all(&db)
            .await
            .expect("the messages");
        assert_eq!(rows.len(), 2);
        assert!(!rows.iter().any(|row| row.contains("key is under")));

        let nobody = format!("/api/conversations/{}", c.newcomer.id);
        let lost = asha.seal(&group, &c.newcomer, "Hello");
        c.post(&c.asha, &nobody, lost)
            .await
            .refused(StatusCode::NOT_FOUND, "ENTITY_NOT_FOUND");
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn only_the_key_of_both_people_seals_a_message(db: DbPool) {
        let c = Community::new(db).await;
        let to_ravi = format!("/api/conversations/{}", c.ravi.id);
        let mut asha = Device::first(&c, &c.asha).await;
        Device::first(&c, &c.ravi).await;
        Device::first(&c, &c.arun).await;
        let with_arun = asha.talk_to(&c, &c.asha, &c.arun).await;
        let with_ravi = asha.talk_to(&c, &c.asha, &c.ravi).await;

        let foreign = asha.seal(&with_arun, &c.ravi, "Hello");
        let mut other_key = asha.seal(&with_ravi, &c.ravi, "Hello");
        other_key["kid"] = foreign["kid"].clone();
        let mut no_group = other_key.clone();
        no_group["groupId"] = json!(c.a101);
        for refused in [foreign, other_key, no_group] {
            c.post(&c.asha, &to_ravi, refused)
                .await
                .refused(StatusCode::UNPROCESSABLE_ENTITY, "MESSAGE_KEY_REPLACED");
        }
        let mut plain = asha.seal(&with_ravi, &c.ravi, "Hello");
        plain["sealed"] = json!("Hello, Ravi");
        c.post(&c.asha, &to_ravi, plain)
            .await
            .refused(StatusCode::BAD_REQUEST, "VALIDATION_ERROR");

        // Ravi leaves the group, as turning encryption off does.
        let leave = format!("/api/auth/sharing/groups/{with_ravi}/leave");
        let left = c.post(&c.ravi, &leave, json!({})).await;
        assert_eq!(left.status, StatusCode::NO_CONTENT, "{}", left.body);
        c.post(&c.asha, &to_ravi, asha.seal(&with_ravi, &c.ravi, "Hello"))
            .await
            .refused(StatusCode::UNPROCESSABLE_ENTITY, "MESSAGE_KEY_REPLACED");
        let key = Device::key(&c, &c.asha, &c.ravi).await;
        asha.open(&c, &c.asha, &with_ravi).await.expect("opened");
        let fits = asha.people.fits(&with_ravi, &c.ravi.id.to_string(), &key);
        assert!(!fits.expect("a key"));
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn a_changed_key_is_never_accepted_silently(db: DbPool) {
        let c = Community::new(db).await;
        let to_asha = format!("/api/conversations/{}", c.asha.id);
        let mut asha = Device::first(&c, &c.asha).await;
        let mut ravi = Device::first(&c, &c.ravi).await;
        let before = asha.talk_to(&c, &c.asha, &c.ravi).await;
        ravi.replace_key(&c, &c.ravi).await;

        let ravi_id = c.ravi.id.to_string();
        let key = Device::key(&c, &c.asha, &c.ravi).await;
        let known = asha.people.familiarity(&ravi_id, &key).expect("a key");
        assert_eq!(format!("{known:?}"), "Changed");
        assert!(!asha.people.fits(&before, &ravi_id, &key).expect("a key"));
        let refused = asha.start(&ravi_id, &key);
        assert_eq!(refused.expect_err("changed").code(), "KEY_CHANGED");

        let after = ravi.talk_to(&c, &c.ravi, &c.asha).await;
        c.post(&c.ravi, &to_asha, ravi.seal(&after, &c.asha, "New phone"))
            .await
            .data(StatusCode::CREATED);
        let refused = asha.open(&c, &c.asha, &after).await;
        assert_eq!(refused.expect_err("changed").code(), "KEY_CHANGED");
        asha.people.accept(&ravi_id, &key, true).expect("accepted");
        asha.open(&c, &c.asha, &after).await.expect("opened");
        assert!(asha.people.fits(&after, &ravi_id, &key).expect("a key"));
        // What they wrote before stays readable.
        asha.open(&c, &c.asha, &before).await.expect("opened");
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn blocks_and_settings_stop_messages_both_ways(db: DbPool) {
        let c = Community::new(db).await;
        let to_ravi = format!("/api/conversations/{}", c.ravi.id);
        let to_asha = format!("/api/conversations/{}", c.asha.id);
        let hello = || {
            json!({
                "id": Uuid::now_v7(),
                "groupId": Uuid::now_v7(),
                "kid": "key",
                "sealed": "AAAA",
            })
        };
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
        let mut asha = Device::first(&c, &c.asha).await;
        Device::first(&c, &c.ravi).await;
        let group = asha.talk_to(&c, &c.asha, &c.ravi).await;
        let hello = || asha.seal(&group, &c.ravi, "Hello");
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
        let mut ravi = Device::first(&c, &c.ravi).await;
        Device::first(&c, &c.asha).await;
        let group = ravi.talk_to(&c, &c.ravi, &c.asha).await;
        c.post(&c.ravi, &to_asha, ravi.seal(&group, &c.asha, "Hello"))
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
