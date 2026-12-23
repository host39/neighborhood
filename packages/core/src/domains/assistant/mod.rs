//! Questions about the community in plain words, for administrators. A language model picks what
//! to look up; the look-ups run through the other services as the person who asks and only read.

mod model;
mod service;
mod tools;

pub use crate::domains::assistant::model::{
    LanguageModel, ModelMessage, ModelReply, ToolCall, ToolSpec,
};
pub use crate::domains::assistant::service::{Answer, AssistantService};
pub use crate::domains::assistant::tools::{AnswerTable, Tools as AssistantTools};
