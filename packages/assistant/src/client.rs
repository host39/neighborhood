use std::fmt;
use std::io;
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use http_body_util::{BodyExt, Full, Limited};
use hyper::body::Bytes;
use hyper::client::conn::http1;
use hyper::header::{AUTHORIZATION, CONTENT_TYPE, HOST, HeaderValue};
use hyper::{Request, StatusCode};
use hyper_util::rt::TokioIo;
use neighborhood_core::{LanguageModel, ModelMessage, ModelReply, ToolSpec};
use rustls::pki_types::ServerName;
use rustls::{ClientConfig, RootCertStore};
use tokio::io::{AsyncRead, AsyncWrite};
use tokio::net::TcpStream;
use tokio::task::JoinSet;
use tokio::time::timeout;
use tokio_rustls::TlsConnector;
use url::{Position, Url};

use crate::wire;

const CONNECT_TIMEOUT: Duration = Duration::from_secs(5);
/// For one reply. A model on a small machine takes its time.
const REPLY_TIMEOUT: Duration = Duration::from_secs(60);
const REPLY_MAX: usize = 1024 * 1024;

/// `Debug` hides it.
#[derive(Clone)]
pub struct ApiKey(HeaderValue);

impl ApiKey {
    /// `None` when it cannot be sent in a header.
    pub fn parse(key: &str) -> Option<Self> {
        let mut value = HeaderValue::from_str(&format!("Bearer {key}")).ok()?;
        value.set_sensitive(true);
        Some(Self(value))
    }
}

impl fmt::Debug for ApiKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter.write_str("ApiKey(..)")
    }
}

#[derive(Clone, Debug)]
pub struct ModelConfig {
    /// The whole address of `chat/completions`, from [`model_url`].
    pub url: Url,
    pub model: String,
    pub key: Option<ApiKey>,
}

/// The address of `chat/completions` under `base`, for example `http://localhost:11434/v1`.
/// `None` when `base` is not an `http` or `https` address, or has a user name, query or fragment.
pub fn model_url(base: &str) -> Option<Url> {
    let base = Url::parse(base).ok()?;
    let plain = matches!(base.scheme(), "http" | "https")
        && base.has_host()
        && base.username().is_empty()
        && base.password().is_none()
        && base.query().is_none()
        && base.fragment().is_none();
    if !plain {
        return None;
    }
    Url::parse(&format!(
        "{}/chat/completions",
        base.as_str().trim_end_matches('/')
    ))
    .ok()
}

pub struct ChatModel {
    config: ModelConfig,
    tls: TlsConnector,
}

#[derive(Debug, thiserror::Error)]
enum ReplyError {
    #[error("assistant.request.invalid")]
    Request,
    #[error("assistant.connection.failed")]
    Connection(#[from] io::Error),
    #[error("assistant.exchange.failed")]
    Exchange(#[from] hyper::Error),
    #[error("assistant.reply.refused")]
    Refused(StatusCode),
    #[error("assistant.reply.unreadable")]
    Unreadable,
}

impl ChatModel {
    pub fn new(config: ModelConfig) -> Result<Self, rustls::Error> {
        let roots: RootCertStore = webpki_roots::TLS_SERVER_ROOTS.iter().cloned().collect();
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let tls = ClientConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()?
            .with_root_certificates(roots)
            .with_no_client_auth();
        Ok(Self {
            config,
            tls: TlsConnector::from(Arc::new(tls)),
        })
    }

    async fn post(&self, body: Vec<u8>) -> Result<ModelReply, ReplyError> {
        let url = &self.config.url;
        let mut request = Request::post(&url[Position::BeforePath..Position::AfterPath])
            .header(HOST, &url[Position::BeforeHost..Position::AfterPort])
            .header(CONTENT_TYPE, "application/json");
        if let Some(ApiKey(key)) = &self.config.key {
            request = request.header(AUTHORIZATION, key);
        }
        let request = request
            .body(Full::from(body))
            .map_err(|_| ReplyError::Request)?;
        let host = url.host_str().ok_or(ReplyError::Request)?;
        // An IPv6 address has brackets in a URL and none elsewhere.
        let host = host.trim_matches(['[', ']']);
        let port = url.port_or_known_default().ok_or(ReplyError::Request)?;
        let stream = timeout(CONNECT_TIMEOUT, TcpStream::connect((host, port)))
            .await
            .map_err(io::Error::from)??;
        if url.scheme() == "https" {
            let name = ServerName::try_from(host.to_owned()).map_err(|_| ReplyError::Request)?;
            exchange(self.tls.connect(name, stream).await?, request).await
        } else {
            exchange(stream, request).await
        }
    }
}

async fn exchange(
    stream: impl AsyncRead + AsyncWrite + Send + Unpin + 'static,
    request: Request<Full<Bytes>>,
) -> Result<ModelReply, ReplyError> {
    let (mut sender, connection) = http1::handshake(TokioIo::new(stream)).await?;
    // Dropping the set closes the connection.
    let mut driver = JoinSet::new();
    driver.spawn(connection);
    let response = sender.send_request(request).await?;
    if !response.status().is_success() {
        return Err(ReplyError::Refused(response.status()));
    }
    let body = Limited::new(response.into_body(), REPLY_MAX)
        .collect()
        .await
        .map_err(|_| ReplyError::Unreadable)?;
    wire::reply(&body.to_bytes()).ok_or(ReplyError::Unreadable)
}

#[async_trait]
impl LanguageModel for ChatModel {
    async fn reply(
        &self,
        instructions: &str,
        messages: &[ModelMessage],
        tools: &[ToolSpec],
    ) -> Option<ModelReply> {
        let body = wire::request(&self.config.model, instructions, messages, tools);
        let answer = timeout(REPLY_TIMEOUT, self.post(body.to_string().into_bytes()))
            .await
            .unwrap_or_else(|elapsed| Err(io::Error::from(elapsed).into()));
        match answer {
            Ok(reply) => Some(reply),
            Err(error) => {
                // What was asked and answered stays out of the log.
                let status = match &error {
                    ReplyError::Refused(status) => Some(status.as_u16()),
                    _ => None,
                };
                tracing::warn!(status, error = %error, "assistant.reply.failed");
                None
            }
        }
    }
}

#[cfg(test)]
mod tests {
    use neighborhood_core::ToolCall;
    use serde_json::{Value, json};
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;

    use super::*;

    /// A model server that gives one request `answer`. Answers its address and what it received.
    async fn server(status: &'static str, answer: Value) -> (Url, JoinSet<(String, Value)>) {
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let port = listener.local_addr().expect("address").port();
        let mut server = JoinSet::new();
        server.spawn(async move {
            let (mut stream, _) = listener.accept().await.expect("a connection");
            let mut received = Vec::new();
            loop {
                assert_ne!(stream.read_buf(&mut received).await.expect("read"), 0);
                let text = String::from_utf8_lossy(&received);
                let Some((head, body)) = text.split_once("\r\n\r\n") else {
                    continue;
                };
                if let Ok(body) = serde_json::from_str(body) {
                    let request = (head.to_owned(), body);
                    let answer = answer.to_string();
                    let length = answer.len();
                    let answer =
                        format!("HTTP/1.1 {status}\r\ncontent-length: {length}\r\n\r\n{answer}");
                    stream.write_all(answer.as_bytes()).await.expect("written");
                    return request;
                }
            }
        });
        let url = model_url(&format!("http://127.0.0.1:{port}/v1/")).expect("valid");
        (url, server)
    }

    fn model(url: Url) -> ChatModel {
        ChatModel::new(ModelConfig {
            url,
            model: "small".to_owned(),
            key: ApiKey::parse("secret"),
        })
        .expect("a TLS configuration")
    }

    #[tokio::test]
    async fn asks_with_the_conversation_and_reads_the_calls() {
        let call = json!({
            "id": "call-2",
            "type": "function",
            "function": { "name": "homes", "arguments": "{\"page\":2}" },
        });
        let answer =
            json!({ "choices": [{ "message": { "content": null, "tool_calls": [call] } }] });
        let (url, mut server) = server("200 OK", answer).await;
        let earlier = ToolCall {
            id: "call-1".to_owned(),
            name: "homes".to_owned(),
            arguments: "{}".to_owned(),
        };
        let messages = [
            ModelMessage::Person("How many homes?".to_owned()),
            ModelMessage::Model(ModelReply {
                text: String::new(),
                calls: vec![earlier],
            }),
            ModelMessage::Result {
                call_id: "call-1".to_owned(),
                content: "[]".to_owned(),
            },
        ];
        let tools = [ToolSpec {
            name: "homes",
            description: "Homes.",
            parameters: json!({ "type": "object" }),
        }];
        let reply = model(url).reply("Be brief.", &messages, &tools).await;
        let reply = reply.expect("a reply");
        assert_eq!(reply.calls[0].id, "call-2");
        assert_eq!(reply.calls[0].arguments, "{\"page\":2}");

        let (head, body) = server.join_next().await.expect("one").expect("served");
        assert!(
            head.starts_with("POST /v1/chat/completions HTTP/1.1"),
            "{head}"
        );
        assert!(head.contains("authorization: Bearer secret"), "{head}");
        assert_eq!(body["model"], "small");
        let roles: Vec<&str> = body["messages"]
            .as_array()
            .expect("messages")
            .iter()
            .filter_map(|message| message["role"].as_str())
            .collect();
        assert_eq!(roles, ["system", "user", "assistant", "tool"]);
        assert_eq!(body["messages"][2]["tool_calls"][0]["id"], "call-1");
        assert_eq!(body["messages"][3]["tool_call_id"], "call-1");
        assert_eq!(body["tools"][0]["function"]["name"], "homes");
    }

    #[tokio::test]
    async fn a_refusal_or_an_empty_message_is_no_reply() {
        let empty = json!({ "choices": [{ "message": { "content": " " } }] });
        for (status, answer) in [("401 Unauthorized", json!({})), ("200 OK", empty)] {
            let (url, _server) = server(status, answer).await;
            assert_eq!(model(url).reply("", &[], &[]).await, None);
        }
        let nobody = model_url("http://127.0.0.1:1/v1").expect("valid");
        assert_eq!(model(nobody).reply("", &[], &[]).await, None);
    }

    #[test]
    fn takes_a_plain_address_and_hides_the_key() {
        let url = model_url("https://models.example.com/v1").expect("valid");
        assert_eq!(
            url.as_str(),
            "https://models.example.com/v1/chat/completions"
        );
        for bad in [
            "models.example.com",
            "ftp://example.com",
            "https://user@example.com",
            "https://example.com?key=1",
        ] {
            assert!(model_url(bad).is_none(), "{bad}");
        }
        let key = ApiKey::parse("secret").expect("a key");
        assert!(!format!("{key:?}").contains("secret"));
    }
}
