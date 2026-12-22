use rsauth::vault::VaultError;
use wasm_bindgen::JsValue;

/// Why something cannot be opened or sealed, in words for people.
#[derive(Debug, thiserror::Error)]
pub enum Failure {
    #[error(transparent)]
    Vault(#[from] VaultError),
    #[error("This page does not understand what the server sent. Reload it.")]
    Json(#[from] serde_json::Error),
    #[error("Your messages cannot be unlocked like that. Choose another way.")]
    MissingWay,
    #[error("Open the conversation again.")]
    ClosedGroup,
    #[error("This message is not from the person that the server names.")]
    OtherPeople,
}

impl Failure {
    pub fn code(&self) -> &'static str {
        match self {
            Self::Vault(
                VaultError::WrongSecret | VaultError::StalePassword | VaultError::RecoveryTypo,
            ) => "WRONG_SECRET",
            Self::Vault(VaultError::Untrusted(_)) => "KEY_UNKNOWN",
            Self::Vault(VaultError::KeyChanged(_)) => "KEY_CHANGED",
            Self::Vault(_) => "ENCRYPTION_FAILED",
            Self::Json(_) => "NOT_UNDERSTOOD",
            Self::MissingWay => "WAY_MISSING",
            Self::ClosedGroup => "GROUP_CLOSED",
            Self::OtherPeople => "SENDER_FORGED",
        }
    }
}

impl From<Failure> for JsValue {
    fn from(failure: Failure) -> Self {
        let thrown = js_sys::Error::new(&failure.to_string());
        thrown.set_name(failure.code());
        thrown.into()
    }
}
