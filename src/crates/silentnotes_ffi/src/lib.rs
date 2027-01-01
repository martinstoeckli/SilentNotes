use silentnotes_crypto::aes_gcm_encryption::AesGcmEncryption;
use silentnotes_crypto::key_derivation_function::{KeyDerivationError, KeyDerivationFunction};
use silentnotes_crypto::pbkdf2_key_derivation::Pbkdf2KeyDerivation;
use silentnotes_crypto::symmetric_encryption_algorithm::{
    CryptoError, SymmetricEncryptionAlgorithm,
};
use silentnotes_crypto::twofish_gcm_encryption::TwofishGcmEncryption;
use silentnotes_crypto::xchacha20_poly1305_encryption::Xchacha20Poly1305Encryption;
use std::ffi::{CStr, c_char};
use std::panic::{RefUnwindSafe, catch_unwind};
use std::slice;
use zeroize::Zeroize;

pub const OK: i32 = 0;
pub const ERR_INVALID_KEY_SIZE: i32 = -1;
pub const ERR_INVALID_NONCE: i32 = -2;
pub const ERR_INVALID_SALT: i32 = -3;
pub const ERR_INVALID_COST: i32 = -4;
pub const ERR_OPERATION_FAILED: i32 = -5;
pub const ERR_NULL_POINTER: i32 = -98;
pub const ERR_PANIC: i32 = -99;

/// Holds a byte array, so it can be passed as return value to other languages.
/// Every ByteBuffer must later be freed by calling [`sn_byte_buffer_free`], its content must not be
/// changed.
///
/// # Fields
///
/// - `ptr` (`*mut u8`) - A raw pointer to the byte array.
/// - `len` (`usize`) - The length of the byte array.
#[repr(C)]
pub struct ByteBuffer {
    pub ptr: *mut u8,
    pub len: usize,
}

impl ByteBuffer {
    const fn null() -> Self {
        ByteBuffer {
            ptr: std::ptr::null_mut(),
            len: 0,
        }
    }

    fn from_vec(v: Vec<u8>) -> Self {
        let boxed = v.into_boxed_slice();
        let len = boxed.len();
        ByteBuffer {
            ptr: Box::into_raw(boxed) as *mut u8,
            len,
        }
    }
}

#[repr(C)]
pub struct ByteBufferResult {
    pub buffer: ByteBuffer,
    pub error: i32,
}

impl ByteBufferResult {
    fn ok(v: Vec<u8>) -> Self {
        ByteBufferResult {
            buffer: ByteBuffer::from_vec(v),
            error: OK,
        }
    }

    fn err(code: i32) -> Self {
        ByteBufferResult {
            buffer: ByteBuffer::null(),
            error: code,
        }
    }
}

/// Frees a [`ByteBuffer`] returned by this library.
///
/// * `buffer` - Memory buffer to free.
/// * `zeroize` - If true, the memory is overwritten with 0 before it is freed.
#[unsafe(no_mangle)]
pub unsafe extern "C" fn sn_byte_buffer_free(buffer: ByteBuffer, zeroize: bool) {
    if !buffer.ptr.is_null() {
        let mut boxed: Box<[u8]> =
            unsafe { Box::from_raw(std::ptr::slice_from_raw_parts_mut(buffer.ptr, buffer.len)) };
        if zeroize {
            boxed.zeroize();
        }
        drop(boxed);
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sn_xchacha20_poly1305_encrypt(
    message: *const u8,
    message_len: usize,
    key: *const u8,
    key_len: usize,
    nonce: *const u8,
    nonce_len: usize,
) -> ByteBufferResult {
    unsafe {
        encrypt_or_decrypt(
            Xchacha20Poly1305Encryption,
            true,
            message,
            message_len,
            key,
            key_len,
            nonce,
            nonce_len,
        )
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sn_xchacha20_poly1305_decrypt(
    cipher: *const u8,
    cipher_len: usize,
    key: *const u8,
    key_len: usize,
    nonce: *const u8,
    nonce_len: usize,
) -> ByteBufferResult {
    unsafe {
        encrypt_or_decrypt(
            Xchacha20Poly1305Encryption,
            false,
            cipher,
            cipher_len,
            key,
            key_len,
            nonce,
            nonce_len,
        )
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sn_aes_gcm_encrypt(
    message: *const u8,
    message_len: usize,
    key: *const u8,
    key_len: usize,
    nonce: *const u8,
    nonce_len: usize,
) -> ByteBufferResult {
    unsafe {
        encrypt_or_decrypt(
            AesGcmEncryption,
            true,
            message,
            message_len,
            key,
            key_len,
            nonce,
            nonce_len,
        )
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sn_aes_gcm_decrypt(
    cipher: *const u8,
    cipher_len: usize,
    key: *const u8,
    key_len: usize,
    nonce: *const u8,
    nonce_len: usize,
) -> ByteBufferResult {
    unsafe {
        encrypt_or_decrypt(
            AesGcmEncryption,
            false,
            cipher,
            cipher_len,
            key,
            key_len,
            nonce,
            nonce_len,
        )
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sn_twofish_gcm_encrypt(
    message: *const u8,
    message_len: usize,
    key: *const u8,
    key_len: usize,
    nonce: *const u8,
    nonce_len: usize,
) -> ByteBufferResult {
    unsafe {
        encrypt_or_decrypt(
            TwofishGcmEncryption,
            true,
            message,
            message_len,
            key,
            key_len,
            nonce,
            nonce_len,
        )
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sn_twofish_gcm_decrypt(
    cipher: *const u8,
    cipher_len: usize,
    key: *const u8,
    key_len: usize,
    nonce: *const u8,
    nonce_len: usize,
) -> ByteBufferResult {
    unsafe {
        encrypt_or_decrypt(
            TwofishGcmEncryption,
            false,
            cipher,
            cipher_len,
            key,
            key_len,
            nonce,
            nonce_len,
        )
    }
}

unsafe fn encrypt_or_decrypt<T: SymmetricEncryptionAlgorithm + RefUnwindSafe>(
    cypher: T,
    encrypt: bool,
    input: *const u8,
    input_len: usize,
    key: *const u8,
    key_len: usize,
    nonce: *const u8,
    nonce_len: usize,
) -> ByteBufferResult {
    let result = catch_unwind(|| {
        let (Some(input_slice), Some(key_slice), Some(nonce_slice)) = (unsafe {
            (make_slice(input, input_len), make_slice(key, key_len), make_slice(nonce, nonce_len))
        }) else {
            return ByteBufferResult::err(ERR_NULL_POINTER);
        };

        let outcome = if encrypt {
            cypher.encrypt(input_slice, key_slice, nonce_slice)
        } else {
            cypher.decrypt(input_slice, key_slice, nonce_slice)
        };
        match outcome {
            Ok(data) => ByteBufferResult::ok(data),
            Err(e) => ByteBufferResult::err(crypto_error_to_error_code(e)),
        }
    });
    result.unwrap_or_else(|_| ByteBufferResult::err(ERR_PANIC))
}

fn crypto_error_to_error_code(error: CryptoError) -> i32 {
    match error {
        CryptoError::InvalidKeySize => ERR_INVALID_KEY_SIZE,
        CryptoError::InvalidNonceSize => ERR_INVALID_NONCE,
        _ => ERR_OPERATION_FAILED,
    }
}

#[unsafe(no_mangle)]
pub unsafe extern "C" fn sn_pbkdf2(
    password: *const u8,
    password_len: usize,
    expected_key_size_bytes: usize,
    salt: *const u8,
    salt_len: usize,
    cost: *const c_char,
) -> ByteBufferResult {
    unsafe {
        derivate_key(
            Pbkdf2KeyDerivation,
            password,
            password_len,
            expected_key_size_bytes,
            salt,
            salt_len,
            cost,
        )
    }
}

unsafe fn derivate_key<T: KeyDerivationFunction + RefUnwindSafe>(
    kdf: T,
    password: *const u8,
    password_len: usize,
    expected_key_size_bytes: usize,
    salt: *const u8,
    salt_len: usize,
    cost: *const c_char,
) -> ByteBufferResult {
    let result = catch_unwind(|| {
        let (Some(password_slice), Some(salt_slice)) =
            (unsafe { (make_slice(password, password_len), make_slice(salt, salt_len)) })
        else {
            return ByteBufferResult::err(ERR_NULL_POINTER);
        };
        if cost.is_null() {
            return ByteBufferResult::err(ERR_NULL_POINTER);
        }
        let Ok(cost_str) = unsafe { CStr::from_ptr(cost) }.to_str() else {
            return ByteBufferResult::err(ERR_INVALID_COST);
        };

        let result = kdf.derive_key_from_password_bytes(
            password_slice,
            expected_key_size_bytes,
            salt_slice,
            cost_str,
        );
        match result {
            Ok(data) => ByteBufferResult::ok(data),
            Err(e) => ByteBufferResult::err(key_derivation_error_to_error_code(e)),
        }
    });
    result.unwrap_or_else(|_| ByteBufferResult::err(ERR_PANIC))
}

fn key_derivation_error_to_error_code(error: KeyDerivationError) -> i32 {
    match error {
        KeyDerivationError::InvalidSalt => ERR_INVALID_SALT,
        KeyDerivationError::InvalidCost => ERR_INVALID_COST,
        KeyDerivationError::InvalidKeySize => ERR_INVALID_KEY_SIZE,
    }
}

/// Creates a slice from a raw pointer (null is allowed only for len 0).
unsafe fn make_slice<'a>(ptr: *const u8, len: usize) -> Option<&'a [u8]> {
    if len == 0 {
        Some(&[])
    } else if ptr.is_null() {
        None
    } else {
        Some(unsafe { slice::from_raw_parts(ptr, len) })
    }
}
