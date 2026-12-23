//! The adapter of core's `LanguageModel` for any server with an OpenAI-compatible
//! `chat/completions` route: a hosted one, or one the community runs itself (Ollama, llama.cpp,
//! vLLM). The operator chooses the address, so it may be on the private network.

mod client;
mod wire;

pub use crate::client::{ApiKey, ChatModel, ModelConfig, model_url};
