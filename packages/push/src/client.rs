use std::io;
use std::net::{IpAddr, SocketAddr};
use std::sync::Arc;
use std::time::Duration;

use async_trait::async_trait;
use http_body_util::Full;
use hyper::body::Bytes;
use hyper::client::conn::http1;
use hyper::header::{AUTHORIZATION, CONTENT_ENCODING, CONTENT_TYPE, HOST};
use hyper::{Request, StatusCode};
use hyper_util::rt::TokioIo;
use jiff::Timestamp;
use neighborhood_core::{Delivery, PushAlert, PushSender};
use rustls::pki_types::ServerName;
use rustls::{ClientConfig, RootCertStore};
use tokio::net::{TcpStream, lookup_host};
use tokio::task::JoinSet;
use tokio::time::timeout;
use tokio_rustls::TlsConnector;
use tokio_rustls::client::TlsStream;
use url::{Host, Position, Url};

use crate::address::{AddressClass, classify};
use crate::seal::seal;
use crate::vapid::{Contact, VapidKey};

/// For one address, so another one still gets a turn.
const CONNECT_TIMEOUT: Duration = Duration::from_secs(3);
/// For everything, from the name lookup to the answer.
const SEND_TIMEOUT: Duration = Duration::from_secs(10);
/// All a message says. Who waits is for the app to ask, signed in.
const MESSAGE: &[u8] = br#"{"kind":"visitor_request"}"#;

#[derive(Clone, Debug)]
pub struct PushConfig {
    pub key: VapidKey,
    pub contact: Contact,
    /// Names of push services that may be at a private address, in lowercase.
    pub private_hosts: Vec<String>,
}

pub struct WebPush {
    config: PushConfig,
    tls: TlsConnector,
}

#[derive(Debug, thiserror::Error)]
enum SendError {
    #[error("push.address.refused")]
    Address,
    #[error("push.device.unusable")]
    Device,
    #[error("push.request.invalid")]
    Request,
    #[error("push.connection.failed")]
    Connection(#[from] io::Error),
    #[error("push.exchange.failed")]
    Exchange(#[from] hyper::Error),
}

impl WebPush {
    pub fn new(config: PushConfig) -> Result<Self, rustls::Error> {
        let roots = webpki_roots::TLS_SERVER_ROOTS.iter().cloned().collect();
        Self::trusting(config, roots)
    }

    fn trusting(config: PushConfig, roots: RootCertStore) -> Result<Self, rustls::Error> {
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

    fn allows(&self, host: &str, ip: IpAddr) -> bool {
        match classify(ip) {
            AddressClass::Public => true,
            AddressClass::Private => self.config.private_hosts.iter().any(|name| name == host),
            AddressClass::Blocked => false,
        }
    }

    /// The endpoint, if it is an `https` address without credentials.
    fn target(&self, endpoint: &str) -> Option<Url> {
        let url = Url::parse(endpoint).ok()?;
        let plain =
            url.scheme() == "https" && url.username().is_empty() && url.password().is_none();
        let literal = match url.host()? {
            Host::Ipv4(ip) => Some(IpAddr::V4(ip)),
            Host::Ipv6(ip) => Some(IpAddr::V6(ip)),
            Host::Domain(_) => None,
        };
        let allowed = literal.is_none_or(|ip| self.allows(&ip.to_string(), ip));
        (plain && allowed).then_some(url)
    }

    /// Connects to an address that was checked itself, so a name cannot change its answer between
    /// the check and the connection.
    async fn connect(&self, url: &Url) -> Result<TlsStream<TcpStream>, SendError> {
        let port = url.port_or_known_default().ok_or(SendError::Request)?;
        let (name, addresses): (String, Vec<SocketAddr>) = match url.host() {
            Some(Host::Domain(name)) => {
                (name.to_owned(), lookup_host((name, port)).await?.collect())
            }
            Some(Host::Ipv4(ip)) => (ip.to_string(), vec![(ip, port).into()]),
            Some(Host::Ipv6(ip)) => (ip.to_string(), vec![(ip, port).into()]),
            None => return Err(SendError::Request),
        };
        let mut failure = SendError::Address;
        for address in addresses {
            if !self.allows(&name, address.ip()) {
                continue;
            }
            match timeout(CONNECT_TIMEOUT, TcpStream::connect(address)).await {
                Ok(Ok(stream)) => {
                    let name = ServerName::try_from(name).map_err(|_| SendError::Request)?;
                    return Ok(self.tls.connect(name, stream).await?);
                }
                Ok(Err(error)) => failure = error.into(),
                Err(elapsed) => failure = io::Error::from(elapsed).into(),
            }
        }
        Err(failure)
    }

    fn request(
        &self,
        url: &Url,
        alert: &PushAlert,
        now: Timestamp,
    ) -> Result<Request<Full<Bytes>>, SendError> {
        let device = &alert.subscription;
        let body =
            seal(MESSAGE, &device.public_key, &device.secret).map_err(|_| SendError::Device)?;
        let origin = url.origin().ascii_serialization();
        let authorization = self
            .config
            .key
            .authorization(&origin, &self.config.contact, now)
            .map_err(|_| SendError::Request)?;
        let lifetime = alert.expires_at.duration_since(now).as_secs().max(0);
        Request::post(&url[Position::BeforePath..Position::AfterQuery])
            .header(HOST, &url[Position::BeforeHost..Position::AfterPort])
            .header(AUTHORIZATION, authorization)
            .header(CONTENT_ENCODING, "aes128gcm")
            .header(CONTENT_TYPE, "application/octet-stream")
            .header("ttl", lifetime)
            .header("urgency", "high")
            .body(Full::from(body))
            .map_err(|_| SendError::Request)
    }

    async fn post(&self, alert: &PushAlert, now: Timestamp) -> Result<StatusCode, SendError> {
        let url = self
            .target(&alert.subscription.endpoint)
            .ok_or(SendError::Address)?;
        let request = self.request(&url, alert, now)?;
        let stream = TokioIo::new(self.connect(&url).await?);
        let (mut sender, connection) = http1::handshake(stream).await?;
        // Dropping the set closes the connection, so an answer's body is never read.
        let mut driver = JoinSet::new();
        driver.spawn(connection);
        Ok(sender.send_request(request).await?.status())
    }
}

#[async_trait]
impl PushSender for WebPush {
    fn public_key(&self) -> &str {
        self.config.key.public()
    }

    fn accepts(&self, endpoint: &str) -> bool {
        self.target(endpoint).is_some()
    }

    async fn send(&self, alert: &PushAlert, now: Timestamp) -> Delivery {
        let answer = timeout(SEND_TIMEOUT, self.post(alert, now))
            .await
            .unwrap_or_else(|elapsed| Err(io::Error::from(elapsed).into()));
        let delivery = match &answer {
            Ok(status) => outcome(*status),
            Err(SendError::Device) => Delivery::Gone,
            Err(SendError::Address | SendError::Request) => Delivery::Refused,
            Err(SendError::Connection(_) | SendError::Exchange(_)) => Delivery::Unavailable,
        };
        // The endpoint stays out of the log: whoever knows it can send to the device.
        if matches!(delivery, Delivery::Refused | Delivery::Unavailable) {
            let status = answer.as_ref().ok().map(StatusCode::as_u16);
            let error = answer.err().map(|error| error.to_string());
            tracing::warn!(status, error, "push.send.failed");
        }
        delivery
    }
}

fn outcome(status: StatusCode) -> Delivery {
    match status {
        StatusCode::NOT_FOUND | StatusCode::GONE => Delivery::Gone,
        StatusCode::TOO_MANY_REQUESTS => Delivery::Unavailable,
        status if status.is_success() => Delivery::Accepted,
        status if status.is_server_error() => Delivery::Unavailable,
        _ => Delivery::Refused,
    }
}

#[cfg(test)]
mod tests {
    use jiff::ToSpan;
    use neighborhood_core::PushSubscription;
    use rcgen::{CertifiedKey, generate_simple_self_signed};
    use ring::agreement::{ECDH_P256, EphemeralPrivateKey};
    use ring::rand::SystemRandom;
    use tokio::io::{AsyncReadExt, AsyncWriteExt};
    use tokio::net::TcpListener;
    use tokio_rustls::TlsAcceptor;
    use uuid::Uuid;

    use super::*;

    const NOW: Timestamp = Timestamp::UNIX_EPOCH;

    fn push(private_hosts: &[&str], roots: RootCertStore) -> WebPush {
        let key = VapidKey::parse(&VapidKey::generate().expect("a key")).expect("readable");
        let config = PushConfig {
            key,
            contact: Contact::parse("mailto:admin@example.com").expect("valid"),
            private_hosts: private_hosts
                .iter()
                .map(|host| (*host).to_owned())
                .collect(),
        };
        WebPush::trusting(config, roots).expect("a TLS configuration")
    }

    fn alert(endpoint: &str) -> PushAlert {
        let random = SystemRandom::new();
        let key = EphemeralPrivateKey::generate(&ECDH_P256, &random)
            .and_then(|key| key.compute_public_key())
            .expect("a device key");
        let [user_id, session_id] = [Uuid::now_v7(), Uuid::now_v7()];
        let device =
            PushSubscription::new(user_id, session_id, endpoint, key.as_ref(), &[7; 16], NOW);
        PushAlert {
            subscription: device.expect("valid"),
            expires_at: NOW + 15.minutes(),
        }
    }

    /// A push service on `localhost` that gives every request `status`. Answers its port, its
    /// certificate, and what it received.
    async fn service(status: &'static str) -> (u16, RootCertStore, JoinSet<Vec<u8>>) {
        let CertifiedKey { cert, signing_key } =
            generate_simple_self_signed(["localhost".to_owned()]).expect("a certificate");
        let mut roots = RootCertStore::empty();
        roots.add(cert.der().clone()).expect("a root");
        let provider = Arc::new(rustls::crypto::aws_lc_rs::default_provider());
        let key = signing_key.serialize_der().try_into().expect("a key");
        let tls = rustls::ServerConfig::builder_with_provider(provider)
            .with_safe_default_protocol_versions()
            .expect("versions")
            .with_no_client_auth()
            .with_single_cert(vec![cert.der().clone()], key)
            .expect("a TLS configuration");
        let listener = TcpListener::bind("127.0.0.1:0").await.expect("bind");
        let port = listener.local_addr().expect("address").port();
        let mut server = JoinSet::new();
        server.spawn(async move {
            let (stream, _) = listener.accept().await.expect("a connection");
            let acceptor = TlsAcceptor::from(Arc::new(tls));
            let mut stream = acceptor.accept(stream).await.expect("TLS");
            let mut received = Vec::new();
            // The request ends with the sealed message.
            while received
                .windows(4)
                .position(|window| window == b"\r\n\r\n")
                .is_none_or(|head| received.len() < head + 4 + SEALED)
            {
                let read = stream.read_buf(&mut received).await.expect("the request");
                assert_ne!(read, 0, "the request ended early");
            }
            let answer = format!("HTTP/1.1 {status}\r\ncontent-length: 0\r\n\r\n");
            stream.write_all(answer.as_bytes()).await.expect("answered");
            received
        });
        (port, roots, server)
    }

    /// Header, message, end mark and tag.
    const SEALED: usize = 16 + 4 + 1 + 65 + MESSAGE.len() + 1 + 16;

    #[tokio::test]
    async fn delivers_a_sealed_message() {
        let (port, roots, mut server) = service("201 Created").await;
        let alert = alert(&format!("https://localhost:{port}/device?id=1"));
        let sent = push(&["localhost"], roots).send(&alert, NOW).await;
        assert_eq!(sent, Delivery::Accepted);
        let received = server.join_next().await.expect("one").expect("served");
        let received = String::from_utf8_lossy(&received);
        let (head, body) = received.split_once("\r\n\r\n").expect("a request");
        assert!(head.starts_with("POST /device?id=1 HTTP/1.1\r\n"), "{head}");
        for line in [
            &format!("host: localhost:{port}"),
            "content-encoding: aes128gcm",
            "ttl: 900",
            "urgency: high",
            "authorization: vapid t=",
        ] {
            assert!(head.contains(line), "{line} in {head}");
        }
        assert!(!body.contains("visitor"));
    }

    #[tokio::test]
    async fn learns_that_a_device_is_gone() {
        let (port, roots, _server) = service("410 Gone").await;
        let alert = alert(&format!("https://localhost:{port}/device"));
        let sent = push(&["localhost"], roots).send(&alert, NOW).await;
        assert_eq!(sent, Delivery::Gone);
    }

    #[tokio::test]
    async fn never_connects_to_a_private_address_the_operator_did_not_name() {
        let (port, roots, mut server) = service("201 Created").await;
        let alert = alert(&format!("https://localhost:{port}/device"));
        let sent = push(&["push.lan"], roots).send(&alert, NOW).await;
        assert_eq!(sent, Delivery::Refused);
        assert!(server.try_join_next().is_none(), "nothing arrived");
    }

    #[tokio::test]
    async fn trusts_only_known_authorities() {
        let (port, _, _server) = service("201 Created").await;
        let push = push(&["localhost"], RootCertStore::empty());
        let alert = alert(&format!("https://localhost:{port}/device"));
        assert_eq!(push.send(&alert, NOW).await, Delivery::Unavailable);
    }

    #[test]
    fn accepts_only_plain_https_addresses() {
        let push = push(&["10.0.0.5"], RootCertStore::empty());
        for endpoint in [
            "https://push.example.com/abc",
            "https://push.example.com:8443/abc",
            "https://8.8.8.8/abc",
            "https://10.0.0.5/abc",
        ] {
            assert!(push.accepts(endpoint), "{endpoint}");
        }
        for endpoint in [
            "http://push.example.com/abc",
            "https://user@push.example.com/abc",
            "https://:secret@push.example.com/abc",
            "https://127.0.0.1/abc",
            "https://0x7f.1/abc",
            "https://10.0.0.6/abc",
            "https://169.254.169.254/latest",
            "https://[::1]/abc",
            "https://",
            "push",
        ] {
            assert!(!push.accepts(endpoint), "{endpoint}");
        }
    }

    #[test]
    fn tells_what_is_worth_another_try() {
        for (status, delivery) in [
            (201, Delivery::Accepted),
            (404, Delivery::Gone),
            (410, Delivery::Gone),
            (429, Delivery::Unavailable),
            (503, Delivery::Unavailable),
            (302, Delivery::Refused),
            (403, Delivery::Refused),
        ] {
            let status = StatusCode::from_u16(status).expect("a status");
            assert_eq!(outcome(status), delivery, "{status}");
        }
    }
}
