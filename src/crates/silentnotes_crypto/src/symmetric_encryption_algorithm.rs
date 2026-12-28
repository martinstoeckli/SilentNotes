// Copyright © 2026 Martin Stoeckli.
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.
use std::error::Error;
use std::fmt;

/// Error returned by a symmetric encryption algorithm.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum CryptoError {
    /// The key has an unexpected length.
    InvalidKeySize,

    /// The nonce has an unexpected length.
    InvalidNonceSize,

    /// Encryption or decryption failed, e.g. because authentication failed.
    OperationFailed,
}

impl fmt::Display for CryptoError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidKeySize => "Invalid key size",
            Self::InvalidNonceSize => "Invalid nonce size",
            Self::OperationFailed => "Encryption or decryption failed",
        };
        f.write_str(message)
    }
}

impl Error for CryptoError {}

/// Implementations of this trait can encrypt data with a specific encryption algorithm.
pub trait SymmetricEncryptionAlgorithm {
    /// Returns the name of the encryptor.
    fn name(&self) -> &str;

    /// Encrypts a message with a binary key. The length of the expected key can be
    /// determined by [`expected_key_size`](Self::expected_key_size). To get a key from a
    /// user password, use an implementation of a key derivation function first.
    ///
    /// * `message` - Plaintext message to encrypt.
    /// * `key` - The key to use for encryption.
    /// * `nonce` - The nonce required for encryption.
    ///
    /// Returns the encrypted cipher.
    fn encrypt(&self, message: &[u8], key: &[u8], nonce: &[u8]) -> Result<Vec<u8>, CryptoError>;

    /// Decrypts the cipher with a binary key.
    ///
    /// * `cipher` - The cipher to decrypt.
    /// * `key` - The key to use for decryption.
    /// * `nonce` - The nonce which was used for encryption.
    ///
    /// Returns the decrypted message.
    fn decrypt(&self, cipher: &[u8], key: &[u8], nonce: &[u8]) -> Result<Vec<u8>, CryptoError>;

    /// Returns the size of the key in bytes, which is expected by the implementing
    /// encryption algorithm.
    fn expected_key_size(&self) -> usize;

    /// Returns the size of the nonce in bytes, which is expected by the implementing
    /// encryption algorithm.
    fn expected_nonce_size(&self) -> usize;
}
