use crate::core::{MessageId, PeerId};
use serde::{Deserialize, Serialize};
use sha2::{Sha256, Digest};

// a chat message
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Message {
    pub id: MessageId,
    pub author_id: PeerId,
    pub content: String,
    pub timestamp: i64,
    pub is_delivered: bool,
    #[serde(default)]
    pub is_edited: bool,
    #[serde(default)]
    pub is_deleted: bool,
    #[serde(default)]
    pub reply_to: Option<MessageId>,
}

impl Message {
    // encrypt before storing in db
    pub fn encrypted(&self, key: &EncryptionKey) -> Self {
        let mut msg = self.clone();
        msg.content = key.encrypt_str(&self.content);
        msg
    }

    // decrypt after reading from db
    pub fn decrypted(&self, key: &EncryptionKey) -> Self {
        let mut msg = self.clone();
        msg.content = key.decrypt_str(&self.content);
        msg
    }
}

// encryption key derived from the user's identity
#[derive(Clone)]
pub struct EncryptionKey {
    key: [u8; 32],
}

impl EncryptionKey {
    // hash the peer id to get a local encryption key
    pub fn from_peer_id(peer_id: &PeerId) -> Self {
        let mut hasher = Sha256::new();
        hasher.update(b"lanchat-local-encryption-v1");
        hasher.update(peer_id.0.as_bytes());
        let result = hasher.finalize();
        let mut key = [0u8; 32];
        key.copy_from_slice(&result);
        Self { key }
    }

    // xor encrypt
    pub fn encrypt(&self, plaintext: &[u8]) -> Vec<u8> {
        plaintext
            .iter()
            .enumerate()
            .map(|(i, &byte)| byte ^ self.key[i % 32])
            .collect()
    }

    // xor decrypt (same as encrypt since xor is symmetric)
    pub fn decrypt(&self, ciphertext: &[u8]) -> Vec<u8> {
        self.encrypt(ciphertext)
    }

    pub fn encrypt_str(&self, plaintext: &str) -> String {
        let encrypted = self.encrypt(plaintext.as_bytes());
        base64_encode(&encrypted)
    }

    pub fn decrypt_str(&self, encoded: &str) -> String {
        match base64_decode(encoded) {
            Ok(decrypted) => {
                let bytes = self.decrypt(&decrypted);
                String::from_utf8_lossy(&bytes).to_string()
            }
            // not base64 = old unencrypted message, just return as-is
            Err(_) => encoded.to_string(),
        }
    }
}

// tiny base64 impl so we don't need another dependency
fn base64_encode(data: &[u8]) -> String {
    const CHARS: &[u8] = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
    let mut result = String::with_capacity((data.len() + 2) / 3 * 4);
    for chunk in data.chunks(3) {
        let b0 = chunk[0] as u32;
        let b1 = if chunk.len() > 1 { chunk[1] as u32 } else { 0 };
        let b2 = if chunk.len() > 2 { chunk[2] as u32 } else { 0 };
        let triple = (b0 << 16) | (b1 << 8) | b2;
        result.push(CHARS[((triple >> 18) & 0x3F) as usize] as char);
        result.push(CHARS[((triple >> 12) & 0x3F) as usize] as char);
        if chunk.len() > 1 {
            result.push(CHARS[((triple >> 6) & 0x3F) as usize] as char);
        } else {
            result.push('=');
        }
        if chunk.len() > 2 {
            result.push(CHARS[(triple & 0x3F) as usize] as char);
        } else {
            result.push('=');
        }
    }
    result
}

fn base64_decode(encoded: &str) -> Result<Vec<u8>, ()> {
    const LOOKUP: [i8; 256] = {
        let mut table = [0i8; 256];
        let chars = b"ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789+/";
        let mut i = 0;
        while i < chars.len() {
            table[chars[i] as usize] = i as i8;
            i += 1;
        }
        table
    };

    let encoded = encoded.trim_end_matches('=');
    let mut result = Vec::with_capacity(encoded.len() * 3 / 4);
    let bytes = encoded.as_bytes();

    for chunk in bytes.chunks(4) {
        if chunk.len() < 2 { break; }
        let v0 = LOOKUP[chunk[0] as usize];
        let v1 = LOOKUP[chunk[1] as usize];
        if v0 < 0 || v1 < 0 { return Err(()); }
        let c0 = v0 as u32;
        let c1 = v1 as u32;

        result.push(((c0 << 2) | (c1 >> 4)) as u8);

        if chunk.len() > 2 {
            let v2 = LOOKUP[chunk[2] as usize];
            if v2 < 0 { return Err(()); }
            let c2 = v2 as u32;
            result.push(((c1 << 4) | (c2 >> 2)) as u8);

            if chunk.len() > 3 {
                let v3 = LOOKUP[chunk[3] as usize];
                if v3 < 0 { return Err(()); }
                let c3 = v3 as u32;
                result.push(((c2 << 6) | c3) as u8);
            }
        }
    }
    Ok(result)
}

// in-memory draft storage (not persisted to db)
pub struct DraftStore {
    drafts: std::collections::HashMap<String, String>,
}

impl Default for DraftStore {
    fn default() -> Self {
        Self::new()
    }
}

impl DraftStore {
    pub fn new() -> Self {
        Self {
            drafts: std::collections::HashMap::new(),
        }
    }

    pub fn save(&mut self, channel_id: &str, content: &str) {
        self.drafts.insert(channel_id.to_string(), content.to_string());
    }

    pub fn load(&self, channel_id: &str) -> Option<&str> {
        self.drafts.get(channel_id).map(|s| s.as_str())
    }

    pub fn delete(&mut self, channel_id: &str) {
        self.drafts.remove(channel_id);
    }

    pub fn clear(&mut self) {
        self.drafts.clear();
    }
}
