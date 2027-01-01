// Copyright © 2026 Martin Stoeckli.
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

use std::fmt;

/// Enumeration of the cost factor types for a key derivation function.
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum KeyDerivationCostType {
    // Can be used with very strong passwords or tokens, which do not require key stretching.
    Low,

    // Can be used for weak user passwords in a client app. The target time is about ¼ sec on a
    // mid-range mobile device.
    High,
}

/// Errors which can occur while deriving a key.
#[derive(Debug)]
pub enum KeyDerivationError {
    InvalidSalt,
    InvalidCost,
    InvalidKeySize,
}

impl fmt::Display for KeyDerivationError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        let message = match self {
            Self::InvalidSalt => "Invalid salt size",
            Self::InvalidCost => "Invalid cost type",
            Self::InvalidKeySize => "Invalid key size",
        };
        f.write_str(message)
    }
}

impl std::error::Error for KeyDerivationError {}

/// Implementations of this trait are key-derivation-functions, to get a (strong) encryption-key
/// from a (weak) user password.
pub trait KeyDerivationFunction {
    /// Gets the name of the key-derivation-function.
    fn name(&self) -> &str;

    /// Generates a key from a password, to be used for encryption or decryption.
    ///
    /// * `password` - User password.
    /// * `expected_key_size_bytes` - Size of the key, expected by the encryption algorithm which
    ///   later uses the generated key.
    /// * `salt` - The salt to use.
    /// * `cost` - The cost factor which controls the necessary time for the calculation
    ///   (the longer the more safe from brute-forcing).
    ///
    /// Returns the key for decryption.
    fn derive_key_from_password(
        &self,
        password: &str,
        expected_key_size_bytes: usize,
        salt: &[u8],
        cost: &str,
    ) -> Result<Vec<u8>, KeyDerivationError>;

    /// Generates a key from a password, to be used for encryption or decryption.
    ///
    /// * `password` - User password as byte sequence.
    /// * `expected_key_size_bytes` - Size of the key, expected by the encryption algorithm which
    ///   later uses the generated key.
    /// * `salt` - The salt to use.
    /// * `cost` - The cost factor which controls the necessary time for the calculation
    ///   (the longer the more safe from brute-forcing).
    ///
    /// Returns the key for decryption.
    fn derive_key_from_password_bytes(
        &self,
        password: &[u8],
        expected_key_size_bytes: usize,
        salt: &[u8],
        cost: &str,
    ) -> Result<Vec<u8>, KeyDerivationError>;

    /// Gets the size of the salt in bytes, which is expected by the implementing
    /// key derivation function.
    fn expected_salt_size_bytes(&self) -> usize;

    /// Gets the recommended cost factor, the implementing algorithm decides about
    /// the meaning of this value.
    fn recommended_cost(&self, cost_type: KeyDerivationCostType) -> String;

    /// Checks whether the cost of the hashing should be adapted to new and faster
    /// hardware. Call this function only to compare `KeyDerivationCostType::High` costs.
    ///
    /// Returns true if the recommended cost factor is higher than `cost`.
    fn needs_rehash_for_high_cost(&self, cost: &str) -> Result<bool, KeyDerivationError>;
}
