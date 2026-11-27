//! The cipher the protocol uses, and the secrets the plugin keeps.
//!
//! The protocol's envelope is AES in CBC mode with PKCS#7 padding
//! and a 256-bit key. The nonce is the initialisation vector, and
//! the verifier is the nonce's own text encrypted with the key: a
//! client proves that it holds the key by encrypting what both sides
//! already know.

use aes::Aes256;
use base64::engine::general_purpose::STANDARD as BASE64;
use base64::Engine;
use cbc::{Decryptor, Encryptor};
use cipher::block_padding::Pkcs7;
use cipher::{BlockModeDecrypt, BlockModeEncrypt, KeyIvInit};
use subtle::ConstantTimeEq;
use zeroize::{Zeroize, ZeroizeOnDrop};

/// The length of the key, in bytes.
const KEY_LENGTH: usize = 32;

/// The length of the nonce, in bytes.
const NONCE_LENGTH: usize = 16;

/// The length of the block, in bytes.
const BLOCK_LENGTH: usize = 16;

/// What went wrong in the cipher.
///
/// An error names what went wrong and carries no secret.
#[derive(Debug, thiserror::Error, PartialEq, Eq)]
pub enum Error {
    /// The key is not the length the cipher wants.
    #[error("the key is not 256 bits long")]
    KeyLength,
    /// The nonce is not the length the cipher wants.
    #[error("the nonce is not 128 bits long")]
    NonceLength,
    /// The text is not base64.
    #[error("the text is not base64")]
    NotBase64,
    /// The padding is not what it should be.
    #[error("the padding is not what it should be")]
    Padding,
}

/// A secret the plugin keeps.
///
/// The bytes are cleared when the secret is dropped, and a secret is
/// never printed and never put in an error message.
#[derive(Clone, Zeroize, ZeroizeOnDrop)]
pub struct Secret(Vec<u8>);

impl Secret {
    /// A secret of the text given.
    pub fn from_text(text: &str) -> Self {
        Self(text.as_bytes().to_vec())
    }

    /// A secret of the bytes given.
    pub fn from_bytes(bytes: Vec<u8>) -> Self {
        Self(bytes)
    }

    /// The bytes of the secret.
    pub fn expose(&self) -> &[u8] {
        &self.0
    }

    /// The secret as text, when it is text.
    pub fn expose_text(&self) -> &str {
        std::str::from_utf8(&self.0).unwrap_or_default()
    }
}

impl std::fmt::Debug for Secret {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        f.write_str("Secret(..)")
    }
}

/// Encrypt with AES-256 in CBC mode, with PKCS#7 padding.
///
/// The nonce is the initialisation vector.
pub fn encrypt(key: &[u8], nonce: &[u8], plaintext: &[u8]) -> Result<Vec<u8>, Error> {
    if key.len() != KEY_LENGTH {
        return Err(Error::KeyLength);
    }
    if nonce.len() != NONCE_LENGTH {
        return Err(Error::NonceLength);
    }
    // The buffer carries the padding as well, and the cipher writes it
    // in place.
    let padding = BLOCK_LENGTH - (plaintext.len() % BLOCK_LENGTH);
    let mut buffer = vec![0u8; plaintext.len() + padding];
    buffer[..plaintext.len()].copy_from_slice(plaintext);
    type Encryptor256 = Encryptor<Aes256>;
    let cipher = Encryptor256::new_from_slices(key, nonce).map_err(|_| Error::KeyLength)?;
    let ciphertext = cipher
        .encrypt_padded::<Pkcs7>(&mut buffer, plaintext.len())
        .map_err(|_| Error::Padding)?;
    Ok(ciphertext.to_vec())
}

/// Decrypt with AES-256 in CBC mode, with PKCS#7 padding.
///
/// The nonce is the initialisation vector.
pub fn decrypt(key: &[u8], nonce: &[u8], ciphertext: &[u8]) -> Result<Vec<u8>, Error> {
    if key.len() != KEY_LENGTH {
        return Err(Error::KeyLength);
    }
    if nonce.len() != NONCE_LENGTH {
        return Err(Error::NonceLength);
    }
    let mut buffer = ciphertext.to_vec();
    type Decryptor256 = Decryptor<Aes256>;
    let cipher = Decryptor256::new_from_slices(key, nonce).map_err(|_| Error::KeyLength)?;
    let plaintext = cipher
        .decrypt_padded::<Pkcs7>(&mut buffer)
        .map_err(|_| Error::Padding)?;
    Ok(plaintext.to_vec())
}

/// The text, in base64.
pub fn to_base64(bytes: &[u8]) -> String {
    BASE64.encode(bytes)
}

/// The bytes of the base64 text.
pub fn from_base64(text: &str) -> Result<Vec<u8>, Error> {
    BASE64.decode(text).map_err(|_| Error::NotBase64)
}

/// Whether the verifier is the nonce encrypted with the key.
///
/// The verifier is the nonce's base64 text, encrypted. The comparison
/// takes the same time whether it matches or not.
pub fn verifies(key: &[u8], nonce: &str, verifier: &str) -> bool {
    let Ok(iv) = from_base64(nonce) else {
        return false;
    };
    let Ok(ciphertext) = from_base64(verifier) else {
        return false;
    };
    let Ok(plaintext) = decrypt(key, &iv, &ciphertext) else {
        return false;
    };
    bool::from(plaintext.ct_eq(nonce.as_bytes()))
}

/// The verifier for an answer: the nonce's base64 text, encrypted.
pub fn make_verifier(key: &[u8], nonce: &str) -> Result<String, Error> {
    let iv = from_base64(nonce)?;
    let ciphertext = encrypt(key, &iv, nonce.as_bytes())?;
    Ok(to_base64(&ciphertext))
}

/// A nonce of the cipher's own.
///
/// The nonce is random, and it is the initialisation vector of the
/// fields that are encrypted under it.
pub fn new_nonce() -> String {
    let mut bytes = [0u8; NONCE_LENGTH];
    rand::Rng::fill_bytes(&mut rand::rng(), &mut bytes);
    to_base64(&bytes)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// A key of the test's own.
    fn key() -> Vec<u8> {
        (0..KEY_LENGTH).map(|n| n as u8).collect()
    }

    /// A nonce of the test's own.
    fn nonce() -> Vec<u8> {
        (0..NONCE_LENGTH).map(|n| (n * 3) as u8).collect()
    }

    #[test]
    fn the_cipher_round_trips() {
        let ciphertext = encrypt(&key(), &nonce(), b"the secret").expect("the text is encrypted");
        let plaintext = decrypt(&key(), &nonce(), &ciphertext).expect("the text is decrypted");
        assert_eq!(plaintext, b"the secret");
    }

    #[test]
    fn the_cipher_produces_the_bytes_it_produced() {
        // The bytes are pinned, so that a change in the cipher is a
        // change in the protocol. They are the bytes OpenSSL's
        // aes-256-cbc produces for the same key, nonce and text.
        let key: Vec<u8> = (0u8..32).collect();
        let nonce: Vec<u8> = (0u8..16).map(|n| n * 7).collect();
        let ciphertext = encrypt(&key, &nonce, b"the secret").expect("the text is encrypted");
        let hex: String = ciphertext
            .iter()
            .map(|byte| format!("{byte:02x}"))
            .collect();
        assert_eq!(hex, "0fc809dd850567571aeb6f7c3153027f");
    }

    #[test]
    fn the_cipher_pads_the_text() {
        // A text that is a whole number of blocks long is padded
        // with a whole block.
        let ciphertext = encrypt(&key(), &nonce(), &[0u8; 16]).expect("the text is encrypted");
        assert_eq!(ciphertext.len(), 32);
        let plaintext = decrypt(&key(), &nonce(), &ciphertext).expect("the text is decrypted");
        assert_eq!(plaintext, vec![0u8; 16]);
    }

    #[test]
    fn the_cipher_refuses_a_key_of_the_wrong_length() {
        assert_eq!(encrypt(&[0u8; 16], &nonce(), b"x"), Err(Error::KeyLength));
        assert_eq!(decrypt(&[0u8; 16], &nonce(), b"x"), Err(Error::KeyLength));
    }

    #[test]
    fn the_cipher_refuses_a_nonce_of_the_wrong_length() {
        assert_eq!(encrypt(&key(), &[0u8; 8], b"x"), Err(Error::NonceLength));
        assert_eq!(decrypt(&key(), &[0u8; 8], b"x"), Err(Error::NonceLength));
    }

    #[test]
    fn the_cipher_refuses_text_that_is_not_padded() {
        // A block of the wrong length is not what the padding says.
        assert_eq!(decrypt(&key(), &nonce(), &[0u8; 16]), Err(Error::Padding));
    }

    #[test]
    fn the_verifier_is_the_nonces_own_text() {
        let nonce = to_base64(&nonce());
        let verifier = make_verifier(&key(), &nonce).expect("the verifier is made");

        // The verifier decrypts to the nonce's text, and not to the
        // nonce's bytes.
        let iv = from_base64(&nonce).expect("the nonce is base64");
        let plaintext = decrypt(&key(), &iv, &from_base64(&verifier).expect("base64"))
            .expect("the verifier is decrypted");
        assert_eq!(plaintext, nonce.as_bytes());
    }

    #[test]
    fn a_verifier_that_matches_is_accepted() {
        let nonce = to_base64(&nonce());
        let verifier = make_verifier(&key(), &nonce).expect("the verifier is made");
        assert!(verifies(&key(), &nonce, &verifier));
    }

    #[test]
    fn a_verifier_that_does_not_match_is_refused() {
        let nonce = to_base64(&nonce());

        // A verifier that decrypts to anything else is refused.
        let other = to_base64(&[9u8; NONCE_LENGTH]);
        let other_verifier = make_verifier(&key(), &other).expect("the verifier is made");
        assert!(!verifies(&key(), &nonce, &other_verifier));

        // And so is one that is not a verifier at all.
        assert!(!verifies(&key(), &nonce, "not base64"));
        assert!(!verifies(&key(), &nonce, &to_base64(b"not a verifier")));
    }

    #[test]
    fn a_verifier_made_with_another_key_is_refused() {
        let nonce = to_base64(&nonce());
        let other_key: Vec<u8> = (0..KEY_LENGTH).map(|n| (n + 1) as u8).collect();
        let verifier = make_verifier(&other_key, &nonce).expect("the verifier is made");
        assert!(!verifies(&key(), &nonce, &verifier));
    }

    #[test]
    fn a_secret_is_never_printed() {
        let secret = Secret::from_text("hunter2");
        let rendered = format!("{secret:?}");
        assert!(
            !rendered.contains("hunter2"),
            "a secret must not be printed: {rendered}"
        );
        assert_eq!(secret.expose_text(), "hunter2");
    }

    #[test]
    fn a_nonce_is_sixteen_bytes_long() {
        let nonce = new_nonce();
        assert_eq!(from_base64(&nonce).expect("the nonce is base64").len(), 16);
    }
}
