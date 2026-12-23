use async_trait::async_trait;
use serde_json::Value;

/// Something the model may ask for.
#[derive(Clone, Debug, PartialEq)]
pub struct ToolSpec {
    pub name: &'static str,
    pub description: &'static str,
    /// JSON Schema of the arguments.
    pub parameters: Value,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ToolCall {
    /// The model's own name for this call, to match the result to it.
    pub id: String,
    pub name: String,
    /// JSON as the model wrote it, which may not fit the schema or be JSON at all.
    pub arguments: String,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub struct ModelReply {
    pub text: String,
    /// Empty when `text` is the answer.
    pub calls: Vec<ToolCall>,
}

#[derive(Clone, Debug, Eq, PartialEq)]
pub enum ModelMessage {
    Person(String),
    Model(ModelReply),
    Result { call_id: String, content: String },
}

#[async_trait]
pub trait LanguageModel: Send + Sync {
    /// The model's next message. `None` when it could not be reached or gave no usable one; the
    /// adapter logs why.
    async fn reply(
        &self,
        instructions: &str,
        messages: &[ModelMessage],
        tools: &[ToolSpec],
    ) -> Option<ModelReply>;
}
