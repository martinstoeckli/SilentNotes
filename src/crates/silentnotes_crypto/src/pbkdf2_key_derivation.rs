// Copyright © 2026 Martin Stoeckli.
// This Source Code Form is subject to the terms of the Mozilla Public
// License, v. 2.0. If a copy of the MPL was not distributed with this
// file, You can obtain one at http://mozilla.org/MPL/2.0/.

use pbkdf2::pbkdf2_hmac;
use sha1::Sha1;

use super::key_derivation_function::{
    KeyDerivationCostType, KeyDerivationError, KeyDerivationFunction,
};

/// Implementation of the `KeyDerivationFunction` trait, using the PBKDF2 algorithm
/// with HMAC-SHA1.
pub struct Pbkdf2KeyDerivation;

impl Pbkdf2KeyDerivation {
    /// Measured ~750ms on a mid-range mobile device of 2023. This value will be increased over
    /// time, to adapt for future hardware.
    const HIGH_COST_ITERATIONS: u32 = 25000;
    const LOW_COST_ITERATIONS: u32 = 1500;
    const SALT_SIZE_BYTES: usize = 16; // 128 bits
}

impl KeyDerivationFunction for Pbkdf2KeyDerivation {
    fn name(&self) -> &str {
        "pbkdf2"
    }

    fn derive_key_from_password(
        &self,
        password: &str,
        expected_key_size_bytes: usize,
        salt: &[u8],
        cost: &str,
    ) -> Result<Vec<u8>, KeyDerivationError> {
        self.derive_key_from_password_bytes(
            password.as_bytes(),
            expected_key_size_bytes,
            salt,
            cost,
        )
    }

    fn derive_key_from_password_bytes(
        &self,
        password: &[u8],
        expected_key_size_bytes: usize,
        salt: &[u8],
        cost: &str,
    ) -> Result<Vec<u8>, KeyDerivationError> {
        if expected_key_size_bytes == 0 {
            return Err(KeyDerivationError::InvalidKeySize);
        }
        if salt.is_empty() {
            return Err(KeyDerivationError::InvalidSalt);
        }
        let rounds: u32 = cost
            .parse::<u32>()
            .map_err(|_| KeyDerivationError::InvalidCost)?;
        if rounds < 1 {
            return Err(KeyDerivationError::InvalidCost);
        }

        let password_bytes: &[u8] = password;
        let mut key: Vec<u8> = vec![0; expected_key_size_bytes];
        pbkdf2_hmac::<Sha1>(password_bytes, salt, rounds, &mut key);
        Ok(key)
    }

    fn expected_salt_size_bytes(&self) -> usize {
        Self::SALT_SIZE_BYTES
    }

    fn recommended_cost(&self, cost_type: KeyDerivationCostType) -> String {
        match cost_type {
            KeyDerivationCostType::Low => Self::LOW_COST_ITERATIONS.to_string(),
            KeyDerivationCostType::High => Self::HIGH_COST_ITERATIONS.to_string(),
        }
    }

    fn needs_rehash_for_high_cost(&self, cost: &str) -> Result<bool, KeyDerivationError> {
        let cost: u32 = cost
            .parse::<u32>()
            .map_err(|_| KeyDerivationError::InvalidCost)?;
        Ok(cost < Self::HIGH_COST_ITERATIONS)
    }
}
