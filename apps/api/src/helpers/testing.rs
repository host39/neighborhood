//! Helpers for colocated route tests: the app without a database, and a whole community on a
//! throwaway one.

use std::collections::VecDeque;
use std::sync::{Arc, Mutex};
use std::time::Duration;

use async_trait::async_trait;
use axum::Router;
use axum::body::Body;
use axum::http::{HeaderMap, Method, Request, StatusCode};
use http_body_util::BodyExt;
use jiff::{SignedDuration, Timestamp};
use neighborhood_core::{
    Clock, Delivery, Environment, GateSettings, LanguageModel, LogLevel, ModelMessage, ModelReply,
    PushAlert, PushSender, SystemClock, ToolCall, ToolSpec,
};
use neighborhood_database::operations::migrate;
use neighborhood_database::{DbConfig, DbPool, DbSsl, NewsFeed};
use neighborhood_vault::{Failure, People, Vault, new_recovery_key};
use serde_json::{Value, json};
use tokio::task::JoinSet;
use tower::ServiceExt;
use uuid::Uuid;

use crate::config::{AppConfig, AppState};
use crate::helpers::auth::testing::{Registering, SETUP_TOKEN, SigningIn, identity};
use crate::helpers::auth::{Identity, testing};
use crate::helpers::bootstrap::wire;
use crate::helpers::{news, push};
use crate::{AppDependencies, create_app};

/// Local config whose database is unreachable (port 1), so readiness reports `down`.
pub fn config() -> AppConfig {
    AppConfig {
        environment: Environment::Local,
        host: "127.0.0.1".to_owned(),
        port: 3000,
        log_level: LogLevel::Error,
        auto_migrate: false,
        cors_allowed_origins: Vec::new(),
        db: DbConfig {
            host: "127.0.0.1".to_owned(),
            port: 1,
            database: "test".to_owned(),
            username: "postgres".to_owned(),
            password: "postgres".to_owned(),
            ssl: DbSsl::Disabled,
            pool_max: 1,
            connection_timeout: Duration::from_millis(500),
        },
        gate: GateSettings {
            zone: jiff::tz::TimeZone::get("Asia/Kolkata").expect("bundled time zones"),
            retention_days: 90,
        },
        push: None,
        model: None,
        identity: testing::config(),
    }
}

/// Every service, on a database that is only reached when it is asked for something.
pub fn offline(config: &AppConfig, identity: &Identity) -> AppState {
    wire(
        neighborhood_database::create_pool(&config.db),
        identity,
        Arc::new(SystemClock),
        config.gate.clone(),
        None,
        None,
    )
}

/// The app with rsauth on fakes and a database it only reaches when a route needs it.
pub async fn app_with(config: AppConfig) -> Router {
    let identity = identity().await;
    let state = offline(&config, &identity);
    create_app(AppDependencies {
        config,
        state,
        identity,
    })
}

pub async fn app() -> Router {
    app_with(config()).await
}

#[derive(Debug)]
pub struct TestResponse {
    pub status: StatusCode,
    pub headers: HeaderMap,
    /// `Value::Null` when the body is not JSON.
    pub body: Value,
    pub bytes: Vec<u8>,
}

impl TestResponse {
    /// Checks the status and takes `data` out of the envelope.
    #[track_caller]
    pub fn data(mut self, status: StatusCode) -> Value {
        assert_eq!(self.status, status, "{}", self.body);
        self.body["data"].take()
    }

    /// Checks for `200` and takes the items out of the envelope.
    #[track_caller]
    pub fn items(mut self) -> Vec<Value> {
        assert_eq!(self.status, StatusCode::OK, "{}", self.body);
        match self.body["items"].take() {
            Value::Array(items) => items,
            other => panic!("not a list: {other}"),
        }
    }

    /// Checks that the request was refused with this status and code.
    #[track_caller]
    pub fn refused(&self, status: StatusCode, code: &str) {
        assert_eq!(self.status, status, "{}", self.body);
        assert_eq!(self.body["code"], code, "{}", self.body);
    }
}

pub async fn send(app: Router, request: Request<Body>) -> TestResponse {
    let response = app.oneshot(request).await.expect("infallible router");
    let status = response.status();
    let headers = response.headers().clone();
    let bytes = response
        .into_body()
        .collect()
        .await
        .expect("body")
        .to_bytes()
        .to_vec();
    TestResponse {
        status,
        headers,
        body: serde_json::from_slice(&bytes).unwrap_or(Value::Null),
        bytes,
    }
}

pub fn request(
    method: Method,
    uri: &str,
    token: Option<&str>,
    body: Option<Value>,
) -> Request<Body> {
    let mut builder = Request::builder().method(method).uri(uri);
    if let Some(token) = token {
        builder = builder.header("authorization", format!("Bearer {token}"));
    }
    match body {
        Some(body) => builder
            .header("content-type", "application/json")
            .body(Body::from(body.to_string())),
        None => builder.body(Body::empty()),
    }
    .expect("request")
}

pub async fn get(app: Router, uri: &str) -> TestResponse {
    send(app, request(Method::GET, uri, None, None)).await
}

/// A clock that only moves when a test moves it.
pub struct TestClock(Mutex<Timestamp>);

impl TestClock {
    pub fn advance(&self, minutes: i64) {
        *self.0.lock().expect("clock") += SignedDuration::from_mins(minutes);
    }
}

impl Clock for TestClock {
    fn now(&self) -> Timestamp {
        *self.0.lock().expect("clock")
    }
}

/// A push service that remembers what it was sent. An endpoint with `gone` in it no longer exists,
/// and the first message to one with `busy` fails.
#[derive(Default)]
pub struct Phones(Mutex<Vec<String>>);

impl Phones {
    pub fn received(&self) -> Vec<String> {
        self.0.lock().expect("phones").clone()
    }

    /// Waits until `count` messages have arrived.
    pub async fn wait(&self, count: usize) -> Vec<String> {
        let arrived = async {
            while self.received().len() < count {
                tokio::time::sleep(Duration::from_millis(10)).await;
            }
        };
        tokio::time::timeout(Duration::from_secs(10), arrived)
            .await
            .expect("the messages arrive");
        self.received()
    }
}

#[async_trait]
impl PushSender for Phones {
    fn public_key(&self) -> &str {
        "server-key"
    }

    fn accepts(&self, endpoint: &str) -> bool {
        !endpoint.contains("localhost")
    }

    async fn send(&self, alert: &PushAlert, _now: Timestamp) -> Delivery {
        let endpoint = alert.subscription.endpoint.clone();
        let mut received = self.0.lock().expect("phones");
        let first = !received.contains(&endpoint);
        received.push(endpoint.clone());
        if endpoint.contains("gone") {
            Delivery::Gone
        } else if endpoint.contains("busy") && first {
            Delivery::Unavailable
        } else {
            Delivery::Accepted
        }
    }
}

/// A model that says what a test told it to, and does not answer once it ran out.
#[derive(Default)]
pub struct TestModel {
    replies: Mutex<VecDeque<ModelReply>>,
    heard: Mutex<Vec<ModelMessage>>,
}

impl TestModel {
    pub fn will(&self, replies: Vec<ModelReply>) {
        *self.replies.lock().expect("replies") = replies.into();
    }

    /// The conversation it was last sent.
    pub fn heard(&self) -> Vec<ModelMessage> {
        self.heard.lock().expect("heard").clone()
    }
}

#[async_trait]
impl LanguageModel for TestModel {
    async fn reply(
        &self,
        _instructions: &str,
        messages: &[ModelMessage],
        _tools: &[ToolSpec],
    ) -> Option<ModelReply> {
        *self.heard.lock().expect("heard") = messages.to_vec();
        self.replies.lock().expect("replies").pop_front()
    }
}

pub fn says(text: &str) -> ModelReply {
    ModelReply {
        text: text.to_owned(),
        calls: Vec::new(),
    }
}

/// The model asks for one tool.
pub fn call(name: &str, arguments: Value) -> ModelReply {
    ModelReply {
        text: String::new(),
        calls: vec![ToolCall {
            id: name.to_owned(),
            name: name.to_owned(),
            arguments: arguments.to_string(),
        }],
    }
}

pub struct Person {
    pub id: Uuid,
    pub token: String,
}

/// The whole app on a throwaway database (`#[sqlx::test]`), with an administrator, somebody at
/// the gate, and three residents: Asha and Arun in A-101, Ravi in B-202. `newcomer` signed up and
/// lives nowhere.
pub struct Community {
    pub app: Router,
    pub state: AppState,
    pub clock: Arc<TestClock>,
    pub phones: Arc<Phones>,
    pub model: Arc<TestModel>,
    _background: JoinSet<()>,
    pub admin: Person,
    pub gate: Person,
    pub asha: Person,
    pub arun: Person,
    pub ravi: Person,
    pub newcomer: Person,
    pub a101: Uuid,
    pub b202: Uuid,
}

const PASSWORD: &str = "correct horse battery staple";

impl Community {
    pub async fn new(db: DbPool) -> Self {
        migrate::prepare(&db, true).await.expect("migrated");
        let identity = Identity::start(db.clone(), &testing::config())
            .await
            .expect("rsauth on Postgres");
        // Monday 09:30 in the community.
        let start = "2026-12-21T04:00:00Z".parse().expect("a time");
        let clock = Arc::new(TestClock(Mutex::new(start)));
        let config = config();
        let phones = Arc::new(Phones::default());
        let model = Arc::new(TestModel::default());
        let state = wire(
            db.clone(),
            &identity,
            clock.clone(),
            config.gate.clone(),
            Some(phones.clone()),
            Some(model.clone()),
        );
        let mut background = JoinSet::new();
        let feed = NewsFeed::start(&db).await.expect("listening");
        background.spawn(news::run(db, feed, state.newsroom.clone()));
        background.spawn(push::run(Arc::clone(&state.push), state.newsroom.clone()));
        let app = create_app(AppDependencies {
            config,
            state: state.clone(),
            identity,
        });

        let admin = person(&app, register(&app).await).await;
        let gate = invite(&app, &admin, "gate", "manager").await;
        let asha = invite(&app, &admin, "asha", "user").await;
        let arun = invite(&app, &admin, "arun", "user").await;
        let ravi = invite(&app, &admin, "ravi", "user").await;
        let newcomer = invite(&app, &admin, "newcomer", "user").await;
        let mut community = Self {
            app,
            state,
            clock,
            phones,
            model,
            _background: background,
            admin,
            gate,
            asha,
            arun,
            ravi,
            newcomer,
            a101: Uuid::nil(),
            b202: Uuid::nil(),
        };
        community.a101 = community.household("A-101", 1_200).await;
        community.b202 = community.household("B-202", 850).await;
        for (home, user) in [
            (community.a101, community.asha.id),
            (community.a101, community.arun.id),
            (community.b202, community.ravi.id),
        ] {
            let uri = format!("/api/households/{home}/members/{user}");
            let added = community.join(&uri).await;
            assert_eq!(added.status, StatusCode::NO_CONTENT, "{}", added.body);
        }
        community
    }

    pub async fn household(&self, label: &str, area: u32) -> Uuid {
        let body = json!({ "label": label, "area": area });
        id(&self
            .post(&self.admin, "/api/households", body)
            .await
            .data(StatusCode::CREATED))
    }

    /// Makes somebody the owner of a home; `uri` is that of the member.
    pub async fn join(&self, uri: &str) -> TestResponse {
        let body = json!({ "relation": "owner" });
        self.put(&self.admin, uri, Some(body)).await
    }

    pub async fn call(
        &self,
        method: Method,
        person: &Person,
        uri: &str,
        body: Option<Value>,
    ) -> TestResponse {
        let request = request(method, uri, Some(&person.token), body);
        send(self.app.clone(), request).await
    }

    pub async fn get(&self, person: &Person, uri: &str) -> TestResponse {
        self.call(Method::GET, person, uri, None).await
    }

    pub async fn post(&self, person: &Person, uri: &str, body: Value) -> TestResponse {
        self.call(Method::POST, person, uri, Some(body)).await
    }

    pub async fn put(&self, person: &Person, uri: &str, body: Option<Value>) -> TestResponse {
        self.call(Method::PUT, person, uri, body).await
    }

    pub async fn patch(&self, person: &Person, uri: &str, body: Value) -> TestResponse {
        self.call(Method::PATCH, person, uri, Some(body)).await
    }

    pub async fn delete(&self, person: &Person, uri: &str) -> TestResponse {
        self.call(Method::DELETE, person, uri, None).await
    }

    /// The kinds of the person's unread notifications, the newest first.
    pub async fn told(&self, person: &Person) -> Vec<String> {
        self.get(person, "/api/notifications?unread=true")
            .await
            .items()
            .iter()
            .map(|notification| text(notification, "kind"))
            .collect()
    }

    /// A time this many minutes from now.
    pub fn at(&self, minutes: i64) -> Timestamp {
        self.clock.now() + SignedDuration::from_mins(minutes)
    }
}

/// A resident's device with the web app's own encryption, unlocked.
pub struct Device {
    user_id: String,
    vault: Vault,
    pub people: People,
    recovery_key: String,
}

const VAULT: &str = "/api/auth/vault";
const SHARING: &str = "/api/auth/sharing";
const GROUPS: &str = "/api/auth/sharing/groups";

fn json_text(text: &str) -> Value {
    serde_json::from_str(text).expect("JSON")
}

impl Device {
    /// Turns encryption on for `person`.
    pub async fn first(c: &Community, person: &Person) -> Self {
        let user_id = person.id.to_string();
        let vault = Vault::generate();
        let recovery_key = new_recovery_key();
        let export_key = "A".repeat(86);
        let body = vault
            .create(&export_key, &recovery_key, 1)
            .expect("a vault");
        c.post(person, VAULT, json_text(&body))
            .await
            .data(StatusCode::CREATED);
        let mut device = Self {
            people: People::start(&user_id).expect("a sharing key"),
            user_id,
            vault,
            recovery_key,
        };
        device.save(c, person).await;
        device
    }

    /// Another device of the same person, which only has the recovery key.
    pub async fn second(&self, c: &Community, person: &Person) -> Self {
        let header = c.get(person, VAULT).await.data(StatusCode::OK).to_string();
        let vault =
            Vault::unlock(&header, "recovery_key", &self.recovery_key, 0).expect("unlocked");
        let stored = c.get(person, SHARING).await.data(StatusCode::OK);
        let people = People::open(vault.keys(), &self.user_id, &stored.to_string(), 0);
        Self {
            people: people.expect("the sharing key"),
            user_id: self.user_id.clone(),
            vault,
            recovery_key: self.recovery_key.clone(),
        }
    }

    pub async fn save(&mut self, c: &Community, person: &Person) {
        let body = self.people.save(self.vault.keys()).expect("a request");
        let stored = c.put(person, SHARING, Some(json_text(&body))).await;
        let revision = stored.data(StatusCode::OK)["revision"].as_i64();
        self.people.saved(revision.expect("a revision"));
    }

    /// Another sharing key in place of the one the neighbors know.
    pub async fn replace_key(&mut self, c: &Community, person: &Person) {
        let revision = self.people.revision();
        self.people = People::start(&self.user_id).expect("a sharing key");
        self.people.saved(revision);
        self.save(c, person).await;
    }

    /// The public key the server hands out for `other`.
    pub async fn key(c: &Community, person: &Person, other: &Person) -> String {
        let uri = format!("{SHARING}/people/{}", other.id);
        c.get(person, &uri).await.data(StatusCode::OK).to_string()
    }

    /// A conversation key for `account`: the group's id, and the body that makes it.
    pub fn start(&mut self, account: &str, key: &str) -> Result<(String, String), Failure> {
        self.people.create_group(self.vault.keys(), account, key)
    }

    /// A conversation key for `person` and `other`, whose sharing key is accepted.
    pub async fn talk_to(&mut self, c: &Community, person: &Person, other: &Person) -> String {
        let key = Self::key(c, person, other).await;
        let account = other.id.to_string();
        let accepted = self.people.accept(&account, &key, false);
        accepted.expect("accepted");
        let (group, body) = self.start(&account, &key).expect("a group");
        c.post(person, GROUPS, json_text(&body))
            .await
            .data(StatusCode::CREATED);
        self.save(c, person).await;
        group
    }

    /// Accepts the conversation key that somebody else made, as answering does.
    pub async fn accept(c: &Community, person: &Person, group: &str) {
        let uri = format!("{GROUPS}/{group}/accept");
        let accepted = c.post(person, &uri, json!({})).await;
        assert_eq!(accepted.status, StatusCode::NO_CONTENT, "{}", accepted.body);
    }

    /// Opens the conversation key that a message names.
    pub async fn open(
        &mut self,
        c: &Community,
        person: &Person,
        group: &str,
    ) -> Result<(), Failure> {
        let from = self.people.epoch(group);
        let from = from.map_or_else(String::new, |epoch| format!("?from={epoch}"));
        let state = c.get(person, &format!("{GROUPS}/{group}{from}")).await;
        let state = state.data(StatusCode::OK).to_string();
        self.people.open_group(group, &state)
    }

    /// The body that sends `text` to `other`.
    pub fn seal(&self, group: &str, other: &Person, text: &str) -> Value {
        let id = Uuid::now_v7().to_string();
        let envelope = self
            .people
            .seal(group, &id, &other.id.to_string(), text)
            .expect("sealed");
        json!({
            "id": id,
            "groupId": group,
            "kid": envelope.kid,
            "sealed": envelope.sealed,
        })
    }

    pub fn unseal(&self, message: &Value) -> Result<String, Failure> {
        let envelope = json!({ "kid": message["kid"], "sealed": message["sealed"] });
        self.people.unseal(
            &text(message, "groupId"),
            &text(message, "id"),
            &text(message, "senderId"),
            &text(message, "recipientId"),
            &serde_json::from_value(envelope).expect("an envelope"),
        )
    }
}

/// The `id` of a record.
#[track_caller]
pub fn id(record: &Value) -> Uuid {
    text(record, "id").parse().expect("an id")
}

#[track_caller]
pub fn text(record: &Value, field: &str) -> String {
    match record[field].as_str() {
        Some(text) => text.to_owned(),
        None => panic!("no {field} in {record}"),
    }
}

async fn person(app: &Router, token: String) -> Person {
    let me = send(
        app.clone(),
        request(Method::GET, "/api/me", Some(&token), None),
    )
    .await
    .data(StatusCode::OK);
    let id = text(&me, "userId").parse().expect("an id");
    Person { id, token }
}

async fn step(
    app: &Router,
    uri: &str,
    token: Option<&str>,
    body: Value,
    status: StatusCode,
) -> Value {
    send(app.clone(), request(Method::POST, uri, token, Some(body)))
        .await
        .data(status)
}

/// Registers the first account, the administrator, and returns its session token.
pub async fn register(app: &Router) -> String {
    let (client, sent) = Registering::start(PASSWORD);
    let body = json!({ "username": "admin", "registrationRequest": sent });
    let uri = "/api/auth/opaque/register/start";
    let started = step(app, uri, None, body, StatusCode::OK).await;
    let body = json!({
        "registration": started["registration"],
        "displayName": "admin",
        "setupToken": SETUP_TOKEN,
        "registrationRecord": client.finish(&text(&started, "registrationResponse")),
    });
    let uri = "/api/auth/opaque/register/finish";
    text(
        &step(app, uri, None, body, StatusCode::CREATED).await,
        "token",
    )
}

/// Another account, invited by the administrator, with the password it chose, signed in.
async fn invite(app: &Router, admin: &Person, username: &str, role: &str) -> Person {
    let body = json!({ "username": username, "displayName": username, "role": role });
    let uri = "/api/admin/users/invite";
    let invited = step(app, uri, Some(&admin.token), body, StatusCode::CREATED).await;

    let (client, sent) = Registering::start(PASSWORD);
    let body = json!({ "enrollment": invited["enrollment"], "registrationRequest": sent });
    let uri = "/api/auth/opaque/enroll/start";
    let started = step(app, uri, None, body, StatusCode::OK).await;
    let body = json!({
        "registration": started["registration"],
        "registrationRecord": client.finish(&text(&started, "registrationResponse")),
    });
    let uri = "/api/auth/opaque/enroll/finish";
    step(app, uri, None, body, StatusCode::OK).await;

    let (client, sent) = SigningIn::start(PASSWORD);
    let body = json!({ "username": username, "credentialRequest": sent });
    let uri = "/api/auth/opaque/login/start";
    let started = step(app, uri, None, body, StatusCode::OK).await;
    let (finalization, server_proof) = client.finish(&text(&started, "credentialResponse"));
    let body = json!({
        "login": started["login"],
        "credentialFinalization": finalization,
        "serverProof": server_proof,
    });
    let uri = "/api/auth/opaque/login/finish";
    let session = step(app, uri, None, body, StatusCode::OK).await;
    person(app, text(&session, "token")).await
}
