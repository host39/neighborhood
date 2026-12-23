//! The JSON of `chat/completions`.

use neighborhood_core::{ModelMessage, ModelReply, ToolCall, ToolSpec};
use serde::Deserialize;
use serde_json::{Value, json};

pub fn request(
    model: &str,
    instructions: &str,
    messages: &[ModelMessage],
    tools: &[ToolSpec],
) -> Value {
    let mut list = vec![json!({ "role": "system", "content": instructions })];
    list.extend(messages.iter().map(message));
    let tools: Vec<Value> = tools
        .iter()
        .map(|tool| {
            json!({
                "type": "function",
                "function": {
                    "name": tool.name,
                    "description": tool.description,
                    "parameters": tool.parameters,
                },
            })
        })
        .collect();
    json!({ "model": model, "messages": list, "tools": tools })
}

fn message(message: &ModelMessage) -> Value {
    match message {
        ModelMessage::Person(text) => json!({ "role": "user", "content": text }),
        ModelMessage::Result { call_id, content } => {
            json!({ "role": "tool", "tool_call_id": call_id, "content": content })
        }
        ModelMessage::Model(reply) if reply.calls.is_empty() => {
            json!({ "role": "assistant", "content": reply.text })
        }
        ModelMessage::Model(reply) => {
            let calls: Vec<Value> = reply
                .calls
                .iter()
                .map(|call| {
                    json!({
                        "id": call.id,
                        "type": "function",
                        "function": { "name": call.name, "arguments": call.arguments },
                    })
                })
                .collect();
            json!({ "role": "assistant", "content": reply.text, "tool_calls": calls })
        }
    }
}

#[derive(Deserialize)]
struct Completion {
    choices: Vec<Choice>,
}

#[derive(Deserialize)]
struct Choice {
    message: Message,
}

#[derive(Deserialize)]
struct Message {
    content: Option<String>,
    #[serde(default)]
    tool_calls: Option<Vec<Call>>,
}

#[derive(Deserialize)]
struct Call {
    id: String,
    function: Function,
}

#[derive(Deserialize)]
struct Function {
    name: String,
    arguments: String,
}

/// `None` when it is no completion, or one that says nothing and asks for nothing.
pub fn reply(body: &[u8]) -> Option<ModelReply> {
    let completion: Completion = serde_json::from_slice(body).ok()?;
    let message = completion.choices.into_iter().next()?.message;
    let reply = ModelReply {
        text: message.content.unwrap_or_default(),
        calls: message
            .tool_calls
            .unwrap_or_default()
            .into_iter()
            .map(|call| ToolCall {
                id: call.id,
                name: call.function.name,
                arguments: call.function.arguments,
            })
            .collect(),
    };
    (!reply.calls.is_empty() || !reply.text.trim().is_empty()).then_some(reply)
}
