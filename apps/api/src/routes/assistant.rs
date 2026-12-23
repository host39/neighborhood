//! Questions about the community in plain words.

use axum::extract::State;
use neighborhood_contracts::{
    AnswerTableResponse, AskAssistantRequest, AssistantAnswerResponse, DetailsResponse, Speaker,
};
use neighborhood_core::{ModelMessage, ModelReply};
use neighborhood_middleware::{HttpError, JsonBody};
use utoipa_axum::router::OpenApiRouter;
use utoipa_axum::routes;

use crate::config::AppState;
use crate::helpers::auth::Caller;
use crate::routes::convert::{Details, details};
use crate::routes::input::Failures;

/// The model may need several look-ups, so this route gets more time than the others.
pub const PATH: &str = "/api/assistant";

pub fn router() -> OpenApiRouter<AppState> {
    OpenApiRouter::new().routes(routes!(ask))
}

/// For administrators, when the server has a model (`assistant` in `/api/me`). It only reads.
#[utoipa::path(
    post,
    path = "/assistant",
    operation_id = "assistant_ask",
    tag = "assistant",
    security(("bearerAuth" = [])),
    request_body = AskAssistantRequest,
    responses((status = OK, description = "The answer", body = DetailsResponse<AssistantAnswerResponse>), Failures)
)]
pub async fn ask(
    State(state): State<AppState>,
    Caller(caller): Caller,
    JsonBody(body): JsonBody<AskAssistantRequest>,
) -> Result<Details<AssistantAnswerResponse>, HttpError> {
    let messages = body
        .messages
        .into_iter()
        .map(|message| match message.speaker {
            Speaker::Person => ModelMessage::Person(message.text),
            Speaker::Assistant => ModelMessage::Model(ModelReply {
                text: message.text,
                calls: Vec::new(),
            }),
        })
        .collect();
    let answer = state.assistant.ask(&caller, messages).await?;
    Ok(details(AssistantAnswerResponse {
        text: answer.text,
        tables: answer
            .tables
            .into_iter()
            .map(|table| AnswerTableResponse {
                columns: table.columns,
                rows: table.rows,
            })
            .collect(),
    }))
}

#[cfg(test)]
mod tests {
    use axum::http::StatusCode;
    use neighborhood_core::ModelMessage;
    use neighborhood_database::DbPool;
    use serde_json::{Value, json};

    use crate::helpers::testing::{Community, app, call, says};

    fn question(text: &str) -> Value {
        json!({ "messages": [{ "speaker": "person", "text": text }] })
    }

    /// What the tools answered, in order.
    fn results(messages: &[ModelMessage]) -> Vec<Value> {
        messages
            .iter()
            .filter_map(|message| match message {
                ModelMessage::Result { content, .. } => {
                    Some(serde_json::from_str(content).expect("JSON"))
                }
                _ => None,
            })
            .collect()
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn looks_up_what_the_model_asks_for(db: DbPool) {
        let c = Community::new(db).await;
        let rate = json!({ "price": 300, "currency": "INR" });
        c.put(&c.admin, "/api/rates/2026-12", Some(rate)).await;
        c.post(&c.admin, "/api/bills/issue", json!({ "month": "2026-12" }))
            .await
            .data(StatusCode::OK);
        c.clock.advance(60 * 24 * 60);
        c.model.will(vec![
            call("billing_by_home", json!({ "late_since": "2026-01" })),
            call("homes", json!({ "query": "asha" })),
            call("bills", json!({ "standing": "overdue" })),
            call("bills", json!({ "standing": "lost" })),
            call("delete_everything", json!({})),
            call(
                "show_table",
                json!({ "columns": ["Home", "Late"], "rows": [["A-101", 1]] }),
            ),
            says("One home."),
        ]);
        let answer = c
            .post(&c.admin, "/api/assistant", question("Who is late?"))
            .await;
        let answer = answer.data(StatusCode::OK);
        assert_eq!(answer["text"], "One home.");
        assert_eq!(answer["tables"][0]["rows"], json!([["A-101", "1"]]));

        let found = results(&c.model.heard());
        assert_eq!(
            found[0]["rows"][0],
            json!({ "home": "A-101", "late": 1, "overdue": 1, "owed": "3600.00 INR" })
        );
        assert_eq!(found[1]["total"], 1);
        assert_eq!(found[1]["rows"][0]["people"], json!(["asha", "arun"]));
        assert_eq!(found[2]["rows"][0]["status"], "overdue");
        assert!(found[3]["error"].is_string());
        assert!(found[4]["error"].is_string());
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn every_tool_works(db: DbPool) {
        let c = Community::new(db).await;
        let tools = [
            "homes",
            "billing_by_home",
            "bills",
            "tickets",
            "visitor_requests",
            "visits",
            "bookings",
            "posts",
        ];
        let mut replies: Vec<_> = tools.map(|name| call(name, json!({}))).into();
        // Eight look-ups are all it gets, so two of them share a turn.
        let last = replies.pop().expect("a reply");
        replies[0].calls.extend(last.calls);
        replies.push(says("Done."));
        c.model.will(replies);
        let answer = c
            .post(&c.admin, "/api/assistant", question("All of it"))
            .await;
        answer.data(StatusCode::OK);
        let found = results(&c.model.heard());
        assert_eq!(found.len(), tools.len());
        for result in found {
            assert!(result["rows"].is_array(), "{result}");
        }
    }

    #[sqlx::test(migrations = false)]
    #[ignore = "requires Postgres; see the local checks in CLAUDE.md"]
    async fn only_administrators_ask_and_nobody_waits_forever(db: DbPool) {
        let c = Community::new(db).await;
        for person in [&c.asha, &c.gate, &c.newcomer] {
            c.post(person, "/api/assistant", question("Who is late?"))
                .await
                .refused(StatusCode::FORBIDDEN, "FORBIDDEN");
            let me = c.get(person, "/api/me").await.data(StatusCode::OK);
            assert_eq!(me["assistant"], false);
        }
        let me = c.get(&c.admin, "/api/me").await.data(StatusCode::OK);
        assert_eq!(me["assistant"], true);

        let ask = c.post(&c.admin, "/api/assistant", question("Hello?")).await;
        ask.refused(StatusCode::UNPROCESSABLE_ENTITY, "ASSISTANT_UNAVAILABLE");
        c.model.will(vec![call("homes", json!({})); 20]);
        let ask = c.post(&c.admin, "/api/assistant", question("Hello?")).await;
        ask.refused(StatusCode::UNPROCESSABLE_ENTITY, "ASSISTANT_GAVE_UP");

        let turn = |speaker: &str| json!({ "speaker": speaker, "text": "Hello" });
        for messages in [
            vec![],
            vec![turn("assistant")],
            vec![turn("person"), turn("assistant")],
            vec![turn("person"), turn("person"), turn("person")],
            vec![json!({ "speaker": "person", "text": " " })],
        ] {
            c.post(&c.admin, "/api/assistant", json!({ "messages": messages }))
                .await
                .refused(StatusCode::BAD_REQUEST, "VALIDATION_ERROR");
        }
    }

    #[tokio::test]
    async fn needs_a_token() {
        let request = crate::helpers::testing::request(
            axum::http::Method::POST,
            super::PATH,
            None,
            Some(question("Hello?")),
        );
        crate::helpers::testing::send(app().await, request)
            .await
            .refused(StatusCode::UNAUTHORIZED, "UNAUTHORIZED");
    }
}
