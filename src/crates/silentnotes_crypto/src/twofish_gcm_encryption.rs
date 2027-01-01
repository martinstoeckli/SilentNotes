// Copyright © 2026 Martin Stoeckli.
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

use super::symmetric_encryption_algorithm::{CryptoError, SymmetricEncryptionAlgorithm};
use aes_gcm::{
    AesGcm, Nonce,
    aead::{Aead, KeyInit, consts::U16},
};
use twofish::Twofish;

type TwofishGcm = AesGcm<Twofish, U16>;

/// Implementation of the [`SymmetricEncryptionAlgorithm`] trait, implementing the
/// Twofish algorithm with the GCM mode (authenticated encryption).
pub struct TwofishGcmEncryption;

impl TwofishGcmEncryption {
    const KEY_SIZE: usize = 32; // Gets the size of the key in bytes (256 bits).
    const NONCE_SIZE: usize = 16; // Size of the nonce in bytes (128 bits).
}

impl SymmetricEncryptionAlgorithm for TwofishGcmEncryption {
    fn name(&self) -> &str {
        "twofish_gcm"
    }

    fn encrypt(&self, message: &[u8], key: &[u8], nonce: &[u8]) -> Result<Vec<u8>, CryptoError> {
        if key.len() != self.expected_key_size() {
            return Err(CryptoError::InvalidKeySize);
        }
        if nonce.len() != self.expected_nonce_size() {
            return Err(CryptoError::InvalidNonceSize);
        }

        let encryptor = TwofishGcm::new_from_slice(key).map_err(|_| CryptoError::InvalidKeySize)?;
        let aes_nonce = Nonce::<U16>::try_from(nonce).map_err(|_| CryptoError::InvalidNonceSize)?;
        let result = Aead::encrypt(&encryptor, &aes_nonce, message)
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

        let decryptor = TwofishGcm::new_from_slice(key).map_err(|_| CryptoError::InvalidKeySize)?;
        let aes_nonce = Nonce::<U16>::try_from(nonce).map_err(|_| CryptoError::InvalidNonceSize)?;
        let result =
            Aead::decrypt(&decryptor, &aes_nonce, cipher).map_err(|_| CryptoError::OperationFailed);
        result
    }

    fn expected_key_size(&self) -> usize {
        TwofishGcmEncryption::KEY_SIZE
    }

    fn expected_nonce_size(&self) -> usize {
        TwofishGcmEncryption::NONCE_SIZE
    }
}
