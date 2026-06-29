use crate::core::{MessageId, PeerId, RoomId, Timestamp};
use crate::storage::Message;
use crate::users::PresenceState;
use ed25519_dalek::{Signature, Signer, SigningKey, Verifier, VerifyingKey};
use serde::{Deserialize, Serialize};
use std::convert::TryFrom;
use thiserror::Error;

#[derive(Error, Debug)]
pub enum ProtocolError {
    #[error(" Serialization error: {0}")]
    Serialization(#[from] serde_json::Error),
    #[error("bad signature")]
    InvalidSignature,
    #[error("missing signature")]
    MissingSignature,
    #[error("bad public key")]
    InvalidPublicKey,
}

// the packet envelope that goes over the wire
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Packet {
    pub sender: PeerId,
    pub timestamp: Timestamp,
    pub payload: Payload,
    pub signature: Option<Vec<u8>>,
}

// what's inside the packet
#[derive(Debug, Clone, Serialize, Deserialize)]
#[serde(tag = "type")]
pub enum Payload {
    Discovery(DiscoveryPayload),
    ChatMessage(ChatMessagePayload),
    PresenceUpdate(PresencePayload),
    TypingIndicator(TypingPayload),
    Sync(SyncPayload),
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct DiscoveryPayload {
    pub username: String,
    pub display_name: String,
    pub app_version: String,
    pub public_key: Vec<u8>,
    pub port: u16,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct ChatMessagePayload {
    pub message_id: MessageId,
    pub channel_id: RoomId,
    pub content: String,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct PresencePayload {
    pub status: PresenceState,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct TypingPayload {
    pub channel_id: RoomId,
    pub is_typing: bool,
}

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SyncPayload {
    pub vector_clock: crate::core::sync::VectorClock,
    pub missing_messages: Vec<Message>,
}

impl Packet {
    // sign a packet before sending
    pub fn new_signed(
        sender: PeerId,
        payload: Payload,
        signing_key: &SigningKey,
    ) -> Result<Self, ProtocolError> {
        let timestamp = Timestamp::now();

        let mut packet = Self {
            sender,
            timestamp,
            payload,
            signature: None,
        };

        let bytes_to_sign = serde_json::to_vec(&packet)?;
        let signature = signing_key.sign(&bytes_to_sign);

        packet.signature = Some(signature.to_bytes().to_vec());

        Ok(packet)
    }

    // verify a packet's signature
    pub fn verify(&self, public_key_bytes: &[u8]) -> Result<(), ProtocolError> {
        let sig_bytes = self
            .signature
            .as_ref()
            .ok_or(ProtocolError::MissingSignature)?;

        if sig_bytes.len() != ed25519_dalek::SIGNATURE_LENGTH {
            return Err(ProtocolError::InvalidSignature);
        }

        let mut sig_array = [0u8; ed25519_dalek::SIGNATURE_LENGTH];
        sig_array.copy_from_slice(sig_bytes);
        let signature = Signature::from_bytes(&sig_array);

        let vk = VerifyingKey::try_from(public_key_bytes)
            .map_err(|_| ProtocolError::InvalidPublicKey)?;

        // recreate packet without signature to get the signed bytes
        let mut packet_to_verify = self.clone();
        packet_to_verify.signature = None;

        let signed_bytes = serde_json::to_vec(&packet_to_verify)?;

        vk.verify(&signed_bytes, &signature)
            .map_err(|_| ProtocolError::InvalidSignature)
    }
}
