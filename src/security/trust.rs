use crate::core::PeerId;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum TrustLevel {
    Unverified,  // haven't verified them yet
    Verified,    // we've done a key exchange
    Blocked,     // explicitly blocked
}

impl Default for TrustLevel {
    fn default() -> Self {
        Self::Unverified
    }
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TrustRecord {
    pub peer_id: PeerId,
    pub trust_level: TrustLevel,
    pub verified_at: Option<i64>,
    pub public_key: Vec<u8>,
    pub display_name: String,
}

// keeps track of which peers we trust
pub struct TrustManager {
    records: HashMap<PeerId, TrustRecord>,
}

impl Default for TrustManager {
    fn default() -> Self {
        Self::new()
    }
}

impl TrustManager {
    pub fn new() -> Self {
        Self {
            records: HashMap::new(),
        }
    }

    pub fn get_trust_level(&self, peer_id: &PeerId) -> TrustLevel {
        self.records
            .get(peer_id)
            .map(|r| r.trust_level)
            .unwrap_or(TrustLevel::Unverified)
    }

    pub fn is_trusted(&self, peer_id: &PeerId) -> bool {
        self.get_trust_level(peer_id) == TrustLevel::Verified
    }

    pub fn is_blocked(&self, peer_id: &PeerId) -> bool {
        self.get_trust_level(peer_id) == TrustLevel::Blocked
    }

    pub fn verify_peer(
        &mut self,
        peer_id: PeerId,
        public_key: Vec<u8>,
        display_name: String,
    ) {
        let now = chrono::Utc::now().timestamp();
        self.records.insert(
            peer_id,
            TrustRecord {
                peer_id,
                trust_level: TrustLevel::Verified,
                verified_at: Some(now),
                public_key,
                display_name,
            },
        );
    }

    pub fn block_peer(&mut self, peer_id: PeerId) {
        if let Some(record) = self.records.get_mut(&peer_id) {
            record.trust_level = TrustLevel::Blocked;
        }
    }

    pub fn unblock_peer(&mut self, peer_id: PeerId) {
        if let Some(record) = self.records.get_mut(&peer_id) {
            record.trust_level = TrustLevel::Unverified;
        }
    }

    pub fn get_all_records(&self) -> &HashMap<PeerId, TrustRecord> {
        &self.records
    }

    pub fn get_record(&self, peer_id: &PeerId) -> Option<&TrustRecord> {
        self.records.get(peer_id)
    }

    pub fn update_public_key(&mut self, peer_id: PeerId, public_key: Vec<u8>) {
        if let Some(record) = self.records.get_mut(&peer_id) {
            record.public_key = public_key;
        }
    }
}
