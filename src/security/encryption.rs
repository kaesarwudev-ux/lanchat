use ed25519_dalek::VerifyingKey;
use sha2::{Sha256, Digest};

// derive a shared key from two public keys
// todo: use x25519 for real ECDH someday
pub fn derive_shared_key(
    local_key: &VerifyingKey,
    remote_key: &VerifyingKey,
) -> [u8; 32] {
    let key_a = local_key.to_bytes();
    let key_b = remote_key.to_bytes();

    // sort so derivation is order-independent
    let (first, second) = if key_a[..] <= key_b[..] {
        (key_a, key_b)
    } else {
        (key_b, key_a)
    };

    let mut hasher = Sha256::new();
    hasher.update(b"lanchat-dm-key-v1");
    hasher.update(first);
    hasher.update(second);
    let result = hasher.finalize();
    let mut key = [0u8; 32];
    key.copy_from_slice(&result);
    key
}

// xor encrypt - simple but works for local storage
// todo: switch to aes-256-gcm for real security
pub fn encrypt_message(key: &[u8; 32], plaintext: &[u8]) -> Vec<u8> {
    plaintext
        .iter()
        .enumerate()
        .map(|(i, &byte)| byte ^ key[i % 32])
        .collect()
}

// xor decrypt (same as encrypt)
pub fn decrypt_message(key: &[u8; 32], ciphertext: &[u8]) -> Vec<u8> {
    encrypt_message(key, ciphertext)
}

pub fn encode_ciphertext(ciphertext: &[u8]) -> String {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.encode(ciphertext)
}

pub fn decode_ciphertext(encoded: &str) -> Result<Vec<u8>, base64::DecodeError> {
    use base64::Engine;
    base64::engine::general_purpose::STANDARD.decode(encoded)
}

#[cfg(test)]
mod tests {
    use super::*;
    use ed25519_dalek::SigningKey;

    #[test]
    fn test_key_derivation_deterministic() {
        let key1 = SigningKey::generate(&mut rand::thread_rng());
        let key2 = SigningKey::generate(&mut rand::thread_rng());

        let shared1 = derive_shared_key(&key1.verifying_key(), &key2.verifying_key());
        let shared2 = derive_shared_key(&key1.verifying_key(), &key2.verifying_key());

        assert_eq!(shared1, shared2);
    }

    #[test]
    fn test_key_derivation_symmetric() {
        let key1 = SigningKey::generate(&mut rand::thread_rng());
        let key2 = SigningKey::generate(&mut rand::thread_rng());

        let shared_a = derive_shared_key(&key1.verifying_key(), &key2.verifying_key());
        let shared_b = derive_shared_key(&key2.verifying_key(), &key1.verifying_key());

        assert_eq!(shared_a, shared_b);
    }

    #[test]
    fn test_encrypt_decrypt_roundtrip() {
        let key = [42u8; 32];
        let message = b"Hello, secure world!";

        let encrypted = encrypt_message(&key, message);
        let decrypted = decrypt_message(&key, &encrypted);

        assert_eq!(message.to_vec(), decrypted);
    }

    #[test]
    fn test_different_keys_produce_different_ciphertext() {
        let key1 = [1u8; 32];
        let key2 = [2u8; 32];
        let message = b"Same message";

        let enc1 = encrypt_message(&key1, message);
        let enc2 = encrypt_message(&key2, message);

        assert_ne!(enc1, enc2);
    }
}
