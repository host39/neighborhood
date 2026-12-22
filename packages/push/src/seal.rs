//! Message encryption for Web Push ([RFC 8291](https://www.rfc-editor.org/rfc/rfc8291)), as one
//! record of `aes128gcm` ([RFC 8188](https://www.rfc-editor.org/rfc/rfc8188)).

use ring::aead::{AES_128_GCM, Aad, LessSafeKey, Nonce, UnboundKey};
use ring::agreement::{ECDH_P256, EphemeralPrivateKey, UnparsedPublicKey, agree_ephemeral};
use ring::error::Unspecified;
use ring::hkdf::{HKDF_SHA256, KeyType, Prk, Salt};
use ring::rand::{SecureRandom, SystemRandom};

/// The push services take bodies of up to 4,096 bytes.
const RECORD_SIZE: u32 = 4_096;
/// Marks the end of the last record.
const LAST: u8 = 2;

struct Length(usize);

impl KeyType for Length {
    fn len(&self) -> usize {
        self.0
    }
}

fn expand<const N: usize>(key: &Prk, info: &[&[u8]]) -> Result<[u8; N], Unspecified> {
    let mut output = [0; N];
    key.expand(info, Length(N))?.fill(&mut output)?;
    Ok(output)
}

/// The body for the device with this P-256 key and secret. Fails when the key is no point on the
/// curve.
pub fn seal(message: &[u8], device_key: &[u8], secret: &[u8]) -> Result<Vec<u8>, Unspecified> {
    let random = SystemRandom::new();
    let mut salt = [0; 16];
    random.fill(&mut salt)?;
    let private = EphemeralPrivateKey::generate(&ECDH_P256, &random)?;
    let own_key = private.compute_public_key()?;
    let device = UnparsedPublicKey::new(&ECDH_P256, device_key);
    agree_ephemeral(private, &device, |shared| {
        encrypt(message, shared, own_key.as_ref(), device_key, secret, &salt)
    })?
}

fn encrypt(
    message: &[u8],
    shared: &[u8],
    own_key: &[u8],
    device_key: &[u8],
    secret: &[u8],
    salt: &[u8],
) -> Result<Vec<u8>, Unspecified> {
    let combined: [u8; 32] = expand(
        &Salt::new(HKDF_SHA256, secret).extract(shared),
        &[b"WebPush: info\0", device_key, own_key],
    )?;
    let derived = Salt::new(HKDF_SHA256, salt).extract(&combined);
    let key: [u8; 16] = expand(&derived, &[b"Content-Encoding: aes128gcm\0"])?;
    let nonce: [u8; 12] = expand(&derived, &[b"Content-Encoding: nonce\0"])?;

    let mut record = [message, &[LAST]].concat();
    LessSafeKey::new(UnboundKey::new(&AES_128_GCM, &key)?).seal_in_place_append_tag(
        Nonce::assume_unique_for_key(nonce),
        Aad::empty(),
        &mut record,
    )?;
    let key_length = u8::try_from(own_key.len()).map_err(|_| Unspecified)?;
    Ok([
        salt,
        &RECORD_SIZE.to_be_bytes(),
        &[key_length],
        own_key,
        &record,
    ]
    .concat())
}

#[cfg(test)]
mod tests {
    use base64::Engine;
    use base64::engine::general_purpose::URL_SAFE_NO_PAD;

    use super::*;

    #[test]
    fn matches_the_example_of_rfc_8291() {
        let decode = |text: &str| URL_SAFE_NO_PAD.decode(text).expect("base64url");
        let body = encrypt(
            b"When I grow up, I want to be a watermelon",
            &decode("kyrL1jIIOHEzg3sM2ZWRHDRB62YACZhhSlknJ672kSs"),
            &decode("BP4z9KsN6nGRTbVYI_c7VJSPQTBtkgcy27mlmlMoZIIgDll6e3vCYLocInmYWAmS6TlzAC8wEqKK6PBru3jl7A8"),
            &decode("BCVxsr7N_eNgVRqvHtD0zTZsEc6-VV-JvLexhqUzORcxaOzi6-AYWXvTBHm4bjyPjs7Vd8pZGH6SRpkNtoIAiw4"),
            &decode("BTBZMqHH6r4Tts7J_aSIgg"),
            &decode("DGv6ra1nlYgDCS1FRnbzlw"),
        )
        .expect("sealed");
        assert_eq!(
            URL_SAFE_NO_PAD.encode(body),
            "DGv6ra1nlYgDCS1FRnbzlwAAEABBBP4z9KsN6nGRTbVYI_c7VJSPQTBtkgcy27mlmlMoZIIgDll6e3vCYLocInmYWAmS6TlzAC8wEqKK6PBru3jl7A_yl95bQpu6cVPTpK4Mqgkf1CXztLVBSt2Ks3oZwbuwXPXLWyouBWLVWGNWQexSgSxsj_Qulcy4a-fN"
        );
    }

    #[test]
    fn refuses_a_key_that_is_no_point() {
        assert!(seal(b"hello", &[4; 65], &[0; 16]).is_err());
    }
}
