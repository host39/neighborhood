use std::fmt;

use jiff::Timestamp;
use uuid::Uuid;

use crate::shared::errors::{DomainError, DomainResult};

const ENDPOINT_MAX: usize = 2_048;

/// One device of a person. Whoever knows the endpoint and the keys can send to it, so `Debug`
/// shows neither.
#[derive(Clone, Eq, PartialEq)]
pub struct PushSubscription {
    pub id: Uuid,
    pub user_id: Uuid,
    /// The device is forgotten when this session ends.
    pub session_id: Uuid,
    /// The address at the push service.
    pub endpoint: String,
    /// The device's P-256 key, uncompressed.
    pub public_key: [u8; 65],
    /// The secret the device shares with whoever may send to it.
    pub secret: [u8; 16],
    pub registered_at: Timestamp,
}

impl PushSubscription {
    pub fn new(
        user_id: Uuid,
        session_id: Uuid,
        endpoint: &str,
        public_key: &[u8],
        secret: &[u8],
        now: Timestamp,
    ) -> DomainResult<Self> {
        let refused = |field: &str| {
            DomainError::validation("This is not a valid push subscription.").with_field(field)
        };
        let shaped = endpoint.len() <= ENDPOINT_MAX
            && endpoint.starts_with("https://")
            && endpoint.bytes().all(|byte| byte.is_ascii_graphic());
        if !shaped {
            return Err(refused("endpoint"));
        }
        Ok(Self {
            id: Uuid::now_v7(),
            user_id,
            session_id,
            endpoint: endpoint.to_owned(),
            public_key: public_key
                .try_into()
                .ok()
                .filter(|key: &[u8; 65]| key[0] == 4)
                .ok_or_else(|| refused("publicKey"))?,
            secret: secret.try_into().map_err(|_| refused("secret"))?,
            registered_at: now,
        })
    }
}

impl fmt::Debug for PushSubscription {
    fn fmt(&self, formatter: &mut fmt::Formatter<'_>) -> fmt::Result {
        formatter
            .debug_struct("PushSubscription")
            .field("id", &self.id)
            .field("user_id", &self.user_id)
            .finish_non_exhaustive()
    }
}

/// Tells one device that somebody waits at the gate, without saying who.
#[derive(Clone, Debug, Eq, PartialEq)]
pub struct PushAlert {
    pub subscription: PushSubscription,
    /// After this the answer would come too late, so nobody needs the alert.
    pub expires_at: Timestamp,
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn checks_what_a_device_registers() {
        let new = |endpoint: &str, key: &[u8], secret: &[u8]| {
            let [user_id, session_id] = [Uuid::now_v7(), Uuid::now_v7()];
            let now = Timestamp::UNIX_EPOCH;
            PushSubscription::new(user_id, session_id, endpoint, key, secret, now)
        };
        let url = "https://push.example.com/abc";
        let (key, secret) = ([4; 65], [1; 16]);
        let device = new(url, &key, &secret).expect("valid");
        assert!(!format!("{device:?}").contains("example"));
        let long = format!("https://{}", "a".repeat(ENDPOINT_MAX));
        for endpoint in ["", "http://push.example.com/", "https://a b", long.as_str()] {
            assert!(new(endpoint, &key, &secret).is_err(), "{endpoint}");
        }
        assert!(new(url, &[2; 65], &secret).is_err());
        assert!(new(url, &key[..64], &secret).is_err());
        assert!(new(url, &key, &secret[..15]).is_err());
    }
}
