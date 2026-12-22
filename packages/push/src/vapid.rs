//! How this server identifies itself to a push service
//! ([RFC 8292](https://www.rfc-editor.org/rfc/rfc8292)).

use std::fmt;
use std::sync::Arc;

use base64::Engine;
use base64::engine::general_purpose::URL_SAFE_NO_PAD;
use jiff::{Timestamp, ToSpan};
use ring::error::Unspecified;
use ring::rand::SystemRandom;
use ring::signature::{ECDSA_P256_SHA256_FIXED_SIGNING, EcdsaKeyPair, KeyPair};
use serde_json::json;

/// Below the 24 hours the push services allow.
const VALID_HOURS: i64 = 12;

/// The server's signing key. A device subscribes for its public half, so with a new key every
/// device has to subscribe again. `Debug` hides it.
#[derive(Clone)]
pub struct VapidKey {
    pair: Arc<EcdsaKeyPair>,
    public: String,
}

impl VapidKey {
    /// A new key in the form [`VapidKey::parse`] reads.
    pub fn generate() -> Result<String, Unspecified> {
        let random = SystemRandom::new();
        let document = EcdsaKeyPair::generate_pkcs8(&ECDSA_P256_SHA256_FIXED_SIGNING, &random)?;
        Ok(URL_SAFE_NO_PAD.encode(document))
    }

    /// Reads a PKCS#8 key in base64url.
    pub fn parse(value: &str) -> Option<Self> {
        let document = URL_SAFE_NO_PAD.decode(value).ok()?;
        let algorithm = &ECDSA_P256_SHA256_FIXED_SIGNING;
        let pair = EcdsaKeyPair::from_pkcs8(algorithm, &document, &SystemRandom::new()).ok()?;
        let public = URL_SAFE_NO_PAD.encode(pair.public_key());
        Some(Self {
            pair: Arc::new(pair),
            public,
        })
    }

    pub fn public(&self) -> &str {
        &self.public
    }

    /// The `Authorization` header for a message to the push service at `origin`.
    pub fn authorization(
        &self,
        origin: &str,
        contact: &Contact,
        now: Timestamp,
    ) -> Result<String, Unspecified> {
        let header = URL_SAFE_NO_PAD.encode(r#"{"typ":"JWT","alg":"ES256"}"#);
        let expires = (now + VALID_HOURS.hours()).as_second();
        let claims = json!({ "aud": origin, "exp": expires, "sub": contact.0 });
        let claims = URL_SAFE_NO_PAD.encode(claims.to_string());
        let signed = format!("{header}.{claims}");
        let signature = self.pair.sign(&SystemRandom::new(), signed.as_bytes())?;
        let signature = URL_SAFE_NO_PAD.encode(signature);
        Ok(format!("vapid t={signed}.{signature}, k={}", self.public))
    }
}

impl fmt::Debug for VapidKey {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("VapidKey")
            .field("public", &self.public)
            .finish_non_exhaustive()
    }
}

/// Where a push service reaches the operator: a `mailto:` or `https://` address.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct Contact(String);

impl Contact {
    pub fn parse(value: &str) -> Option<Self> {
        let rest = match value.strip_prefix("mailto:") {
            Some(address) => address.split_once('@').map(|(_, host)| host)?,
            None => value.strip_prefix("https://")?,
        };
        let shaped = !rest.is_empty() && value.bytes().all(|byte| byte.is_ascii_graphic());
        shaped.then(|| Self(value.to_owned()))
    }
}

#[cfg(test)]
mod tests {
    use ring::signature::{ECDSA_P256_SHA256_FIXED, UnparsedPublicKey};
    use serde_json::Value;

    use super::*;

    #[test]
    fn signs_for_one_push_service() {
        let key = VapidKey::parse(&VapidKey::generate().expect("a key")).expect("readable");
        let contact = Contact::parse("mailto:admin@example.com").expect("valid");
        let header = key
            .authorization("https://push.example.com", &contact, Timestamp::UNIX_EPOCH)
            .expect("signed");
        let (token, public) = header
            .strip_prefix("vapid t=")
            .and_then(|rest| rest.split_once(", k="))
            .expect("the header's shape");
        assert_eq!(public, key.public());

        let decode = |text: &str| URL_SAFE_NO_PAD.decode(text).expect("base64url");
        let (signed, signature) = token.rsplit_once('.').expect("a signature");
        UnparsedPublicKey::new(&ECDSA_P256_SHA256_FIXED, decode(public))
            .verify(signed.as_bytes(), &decode(signature))
            .expect("the key's signature");
        let (_, claims) = signed.split_once('.').expect("claims");
        let claims: Value = serde_json::from_slice(&decode(claims)).expect("JSON");
        assert_eq!(claims["aud"], "https://push.example.com");
        assert_eq!(claims["exp"], VALID_HOURS * 60 * 60);
        assert_eq!(claims["sub"], "mailto:admin@example.com");
    }

    #[test]
    fn refuses_other_keys_and_contacts() {
        for key in ["", "short", "AAAA"] {
            assert!(VapidKey::parse(key).is_none(), "{key}");
        }
        assert!(Contact::parse("https://example.com/contact").is_some());
        for contact in [
            "",
            "admin@example.com",
            "mailto:admin",
            "mailto:a@",
            "https://",
            "https://a b",
        ] {
            assert!(Contact::parse(contact).is_none(), "{contact}");
        }
    }
}
