using System;
using System.Runtime.InteropServices;

namespace SilentNotes.Rust
{
    public static class SilentNotesRustBridge
    {
        public const int OK = 0;
        public const int InvalidKeySize = -1;
        public const int InvalidNonceSize = -2;
        public const int InvalidSalt = -3;
        public const int InvalidCost = -4;
        public const int OperationFailed = -5;
        public const int NullPointer = -98;
        public const int Panic = -99;

        public static byte[] XChaCha20Poly1305Encrypt(byte[] message, byte[] key, byte[] nonce)
            => EncryptOrDecrypt(NativeMethods.XChaCha20Poly1305Encrypt, message, key, nonce);

        public static byte[] XChaCha20Poly1305Decrypt(byte[] cipher, byte[] key, byte[] nonce)
            => EncryptOrDecrypt(NativeMethods.XChaCha20Poly1305Decrypt, cipher, key, nonce);

        public static byte[] AesGcmEncrypt(byte[] message, byte[] key, byte[] nonce)
            => EncryptOrDecrypt(NativeMethods.AesGcmEncrypt, message, key, nonce);

        public static byte[] AesGcmDecrypt(byte[] cipher, byte[] key, byte[] nonce)
            => EncryptOrDecrypt(NativeMethods.AesGcmDecrypt, cipher, key, nonce);

        public static byte[] TwofishGcmEncrypt(byte[] message, byte[] key, byte[] nonce)
            => EncryptOrDecrypt(NativeMethods.TwofishGcmEncrypt, message, key, nonce);

        public static byte[] TwofishGcmDecrypt(byte[] cipher, byte[] key, byte[] nonce)
            => EncryptOrDecrypt(NativeMethods.TwofishGcmDecrypt, cipher, key, nonce);

        public static byte[] Pbkdf2(byte[] password, int expectedKeySizeBytes, byte[] salt, string cost)
            => DeriveKey(NativeMethods.Pbkdf2, password, expectedKeySizeBytes, salt, cost);

        private delegate NativeMethods.ByteBufferResult CryptoFunction(
            byte[] input, nuint inputLen,
            byte[] key, nuint keyLen,
            byte[] nonce, nuint nonceLen);

        private static byte[] EncryptOrDecrypt(CryptoFunction function, byte[] input, byte[] key, byte[] nonce)
        {
            var result = function(
                input, (nuint)input.Length,
                key, (nuint)key.Length,
                nonce, (nuint)nonce.Length);

            using (var handle = new ByteBufferHandle(result.Buffer))
            {
                if (result.Error != OK)
                    throw new RustCryptoException(result.Error);
                else
                    return handle.ToArray();
            }
        }

        private delegate NativeMethods.ByteBufferResult KdfFunction(
            byte[] password, nuint passwordLen,
            nuint expectedKeySizeBytes,
            byte[] salt, nuint saltLen,
            string cost);

        private static byte[] DeriveKey(KdfFunction function, byte[] password, int expectedKeySizeBytes, byte[] salt, string cost)
        {
            if (expectedKeySizeBytes < 0)
                throw new RustCryptoException(InvalidKeySize);

            var result = function(
                password, (nuint)password.Length,
                (nuint)expectedKeySizeBytes,
                salt, (nuint)salt.Length,
                cost);

            using (var handle = new ByteBufferHandle(result.Buffer))
            {
                if (result.Error != OK)
                    throw new RustCryptoException(result.Error);
                else
                    return handle.ToArray();
            }
        }
    }

    public class RustCryptoException : Exception
    {
        public RustCryptoException(int errorCode)
            : base(string.Format("The crypto operation failed with error code: {0}", errorCode))
        {
            ErrorCode = errorCode;
        }

        public int ErrorCode { get; }
    }

    /// <summary>
    /// Dll imports from the silentnotes_ffi.dll / silentnotes_ffi.so Rust library.
    /// </summary>
    internal static class NativeMethods
    {
        private const string LibraryName = "silentnotes_ffi";

        [StructLayout(LayoutKind.Sequential)]
        internal struct ByteBuffer
        {
            public IntPtr Ptr;
            public nuint Len;
        }

        [StructLayout(LayoutKind.Sequential)]
        internal struct ByteBufferResult
        {
            public ByteBuffer Buffer;
            public int Error;
        }

        [DllImport(LibraryName, EntryPoint = "sn_xchacha20_poly1305_encrypt", CallingConvention = CallingConvention.Cdecl)]
        internal static extern ByteBufferResult XChaCha20Poly1305Encrypt(
            byte[] message, nuint messageLen, byte[] key, nuint keyLen, byte[] nonce, nuint nonceLen);

        [DllImport(LibraryName, EntryPoint = "sn_xchacha20_poly1305_decrypt", CallingConvention = CallingConvention.Cdecl)]
        internal static extern ByteBufferResult XChaCha20Poly1305Decrypt(
            byte[] cipher, nuint cipherLen, byte[] key, nuint keyLen, byte[] nonce, nuint nonceLen);

        [DllImport(LibraryName, EntryPoint = "sn_aes_gcm_encrypt", CallingConvention = CallingConvention.Cdecl)]
        internal static extern ByteBufferResult AesGcmEncrypt(
            byte[] message, nuint messageLen, byte[] key, nuint keyLen, byte[] nonce, nuint nonceLen);

        [DllImport(LibraryName, EntryPoint = "sn_aes_gcm_decrypt", CallingConvention = CallingConvention.Cdecl)]
        internal static extern ByteBufferResult AesGcmDecrypt(
            byte[] cipher, nuint cipherLen, byte[] key, nuint keyLen, byte[] nonce, nuint nonceLen);

        [DllImport(LibraryName, EntryPoint = "sn_twofish_gcm_encrypt", CallingConvention = CallingConvention.Cdecl)]
        internal static extern ByteBufferResult TwofishGcmEncrypt(
            byte[] message, nuint messageLen, byte[] key, nuint keyLen, byte[] nonce, nuint nonceLen);

        [DllImport(LibraryName, EntryPoint = "sn_twofish_gcm_decrypt", CallingConvention = CallingConvention.Cdecl)]
        internal static extern ByteBufferResult TwofishGcmDecrypt(
            byte[] cipher, nuint cipherLen, byte[] key, nuint keyLen, byte[] nonce, nuint nonceLen);

        [DllImport(LibraryName, EntryPoint = "sn_byte_buffer_free", CallingConvention = CallingConvention.Cdecl)]
        internal static extern void ByteBufferFree(
            ByteBuffer buffer, [MarshalAs(UnmanagedType.U1)] bool zeroize);

        [DllImport(LibraryName, EntryPoint = "sn_pbkdf2", CallingConvention = CallingConvention.Cdecl)]
        internal static extern ByteBufferResult Pbkdf2(
            byte[] password, nuint passwordLen,
            nuint expectedKeySizeBytes,
            byte[] salt, nuint saltLen,
            [MarshalAs(UnmanagedType.LPUTF8Str)] string cost);
    }

    /// <summary>
    /// Owns a Rust <see cref="NativeMethods.ByteBuffer"/> and guarantees that it is freed.
    /// </summary>
    internal sealed class ByteBufferHandle : SafeHandle
    {
        private NativeMethods.ByteBuffer _buffer;

        public ByteBufferHandle(NativeMethods.ByteBuffer buffer)
            : base(IntPtr.Zero, true)
        {
            _buffer = buffer;
            SetHandle(_buffer.Ptr);
        }

        public override bool IsInvalid => _buffer.Ptr == IntPtr.Zero;

        public byte[] ToArray()
        {
            if (IsInvalid)
                return Array.Empty<byte>();

            var result = new byte[_buffer.Len];
            Marshal.Copy(_buffer.Ptr, result, 0, result.Length);
            return result;
        }

        protected override bool ReleaseHandle()
        {
            NativeMethods.ByteBufferFree(_buffer, true);
            return true;
        }
    }
}