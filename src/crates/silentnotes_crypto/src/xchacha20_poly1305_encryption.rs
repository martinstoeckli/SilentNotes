// Copyright © 2026 Martin Stoeckli.
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

use super::symmetric_encryption_algorithm::{CryptoError, SymmetricEncryptionAlgorithm};
use chacha20poly1305::{
    XChaCha20Poly1305, XNonce,
    aead::{Aead, KeyInit},
};

/// Implementation of the [`SymmetricEncryptionAlgorithm`] trait, implementing the
/// XChaCha20-Poly1305 algorithm (authenticated encryption). It is intended to be compatible with
/// the libsodium library.
pub struct Xchacha20Poly1305Encryption;

impl Xchacha20Poly1305Encryption {
    const KEY_SIZE: usize = 32; // Gets the size of the key in bytes (256 bits).
    const NONCE_SIZE: usize = 24; // Size of the nonce in bytes (192 bits).
}

impl SymmetricEncryptionAlgorithm for Xchacha20Poly1305Encryption {
    fn name(&self) -> &str {
        "xchacha20_poly1305"
    }

    fn encrypt(&self, message: &[u8], key: &[u8], nonce: &[u8]) -> Result<Vec<u8>, CryptoError> {
        if key.len() != self.expected_key_size() {
            return Err(CryptoError::InvalidKeySize);
        }
        if nonce.len() != self.expected_nonce_size() {
            return Err(CryptoError::InvalidNonceSize);
        }

        let encryptor =
            XChaCha20Poly1305::new_from_slice(key).map_err(|_| CryptoError::InvalidKeySize)?;
        let chacha_nonce = XNonce::try_from(nonce).map_err(|_| CryptoError::InvalidNonceSize)?;
        let result = encryptor
            .encrypt(&chacha_nonce, message)
            .map_err(|_| CryptoError::OperationFailed);
        result
    }

    fn decrypt(&self, cipher: &[u8], key: &[u8], nonce: &[u8]) -> Result<Vec<u8>, CryptoError> {
        if key.len() != self.expected_key_size() {
            return Err(CryptoError::InvalidKeySize);
        }
        if nonce.len() != self.expected_nonce_size() {
            return Err(CryptoError::InvalidNonceSize);
        }

        let decryptor =
            XChaCha20Poly1305::new_from_slice(key).map_err(|_| CryptoError::InvalidKeySize)?;
        let chacha_nonce = XNonce::try_from(nonce).map_err(|_| CryptoError::InvalidNonceSize)?;
        let result = decryptor
            .decrypt(&chacha_nonce, cipher)
            .map_err(|_| CryptoError::OperationFailed);
        result
    }

    fn expected_key_size(&self) -> usize {
        Xchacha20Poly1305Encryption::KEY_SIZE
    }

    fn expected_nonce_size(&self) -> usize {
        Xchacha20Poly1305Encryption::NONCE_SIZE
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use hex::FromHex;

    #[test]
    fn name_is_correct() {
        let cipher = Xchacha20Poly1305Encryption;
        assert_eq!("xchacha20_poly1305", cipher.name());
    }

    #[test]
    fn encrypt_with_test_vector() {
        let message = Vec::from_hex(
            "4c616469657320616e642047656e746c656d656e206f662074686520636c617373206f66202739393a2049\
             66204920636f756c64206f6666657220796f75206f6e6c79206f6e652074697020666f7220746865206675\
             747572652c2073756e73637265656e20776f756c642062652069742e",
        )
        .unwrap();
        let key = Vec::from_hex("808182838485868788898a8b8c8d8e8f909192939495969798999a9b9c9d9e9f")
            .unwrap();
        let nonce = Vec::from_hex("07000000404142434445464748494a4b0000000000000000").unwrap();
        let expected_cipher = Vec::from_hex(
            "453c0693a7407f04ff4c56aedb17a3c0a1afff01174930fc22287c33dbcf0ac8b89ad929530a1bb3ab5e69\
             f24c7f6070c8f840c9abb4f69fbfc8a7ff5126faeebbb55805ee9c1cf2ce5a57263287aec5780f04ec324c\
             3514122cfc3231fc1a8b718a62863730a2702bb76366116bed09e0fdd4c860b7074be894fac9697399be5c\
             c1",
        )
        .unwrap();

        let encryptor = Xchacha20Poly1305Encryption;
        let cypher = encryptor.encrypt(&message, &key, &nonce).unwrap();
        assert_eq!(expected_cipher, cypher);
    }

    #[test]
    fn encrypt_then_decrypt_returns_original_message() {
        let message = "The brown fox jumps over the lazy 🐢🖐🏿 doc.".as_bytes();
        let key: [u8; Xchacha20Poly1305Encryption::KEY_SIZE] =
            [88; Xchacha20Poly1305Encryption::KEY_SIZE];
        let nonce: [u8; Xchacha20Poly1305Encryption::NONCE_SIZE] =
            [99; Xchacha20Poly1305Encryption::NONCE_SIZE];

        let encryptor = Xchacha20Poly1305Encryption;
        let cipher = encryptor.encrypt(message, &key, &nonce).unwrap();
        let decrypted = encryptor.decrypt(&cipher, &key, &nonce).unwrap();
        assert_eq!(decrypted, message);
    }

    #[test]
    fn encrypt_then_decrypt_returns_empty_message() {
        let message = [];
        let key: [u8; Xchacha20Poly1305Encryption::KEY_SIZE] =
            [88; Xchacha20Poly1305Encryption::KEY_SIZE];
        let nonce: [u8; Xchacha20Poly1305Encryption::NONCE_SIZE] =
            [99; Xchacha20Poly1305Encryption::NONCE_SIZE];

        let encryptor = Xchacha20Poly1305Encryption;
        let cipher = encryptor.encrypt(&message, &key, &nonce).unwrap();
        let decrypted = encryptor.decrypt(&cipher, &key, &nonce).unwrap();
        assert_eq!(decrypted, message);
    }
}
