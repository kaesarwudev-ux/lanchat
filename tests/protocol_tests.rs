use lanchat::core::protocol::{Packet, Payload, DiscoveryPayload, ChatMessagePayload};
use lanchat::core::{PeerId, RoomId, MessageId};
use ed25519_dalek::SigningKey;

#[test]
fn test_packet_creation_and_verification() {
    let signing_key = SigningKey::generate(&mut rand::thread_rng());
    let peer_id = PeerId(uuid::Uuid::new_v4());

    let payload = Payload::Discovery(DiscoveryPayload {
        username: "test_user".to_string(),
        display_name: "Test User".to_string(),
        app_version: "0.1.0".to_string(),
        public_key: signing_key.verifying_key().to_bytes().to_vec(),
        port: 8080,
    });

    let packet = Packet::new_signed(peer_id, payload, &signing_key).unwrap();

    assert_eq!(packet.sender, peer_id);
    assert!(packet.signature.is_some());

    // Verify with correct key
    let result = packet.verify(&signing_key.verifying_key().to_bytes());
    assert!(result.is_ok());
}

#[test]
fn test_packet_verification_wrong_key() {
    let signing_key = SigningKey::generate(&mut rand::thread_rng());
    let wrong_key = SigningKey::generate(&mut rand::thread_rng());
    let peer_id = PeerId(uuid::Uuid::new_v4());

    let payload = Payload::Discovery(DiscoveryPayload {
        username: "test_user".to_string(),
        display_name: "Test User".to_string(),
        app_version: "0.1.0".to_string(),
        public_key: signing_key.verifying_key().to_bytes().to_vec(),
        port: 8080,
    });

    let packet = Packet::new_signed(peer_id, payload, &signing_key).unwrap();

    // Verify with wrong key should fail
    let result = packet.verify(&wrong_key.verifying_key().to_bytes());
    assert!(result.is_err());
}

#[test]
fn test_chat_message_payload_serialization() {
    let payload = Payload::ChatMessage(ChatMessagePayload {
        message_id: MessageId(uuid::Uuid::new_v4()),
        channel_id: RoomId(uuid::Uuid::new_v4()),
        content: "Hello, world!".to_string(),
    });

    let json = serde_json::to_string(&payload).unwrap();
    let deserialized: Payload = serde_json::from_str(&json).unwrap();

    match deserialized {
        Payload::ChatMessage(msg) => {
            assert_eq!(msg.content, "Hello, world!");
        }
        _ => panic!("Wrong payload type"),
    }
}

#[test]
fn test_packet_json_roundtrip() {
    let signing_key = SigningKey::generate(&mut rand::thread_rng());
    let peer_id = PeerId(uuid::Uuid::new_v4());

    let payload = Payload::ChatMessage(ChatMessagePayload {
        message_id: MessageId(uuid::Uuid::new_v4()),
        channel_id: RoomId(uuid::Uuid::new_v4()),
        content: "Test message".to_string(),
    });

    let packet = Packet::new_signed(peer_id, payload, &signing_key).unwrap();

    let json = serde_json::to_string(&packet).unwrap();
    let deserialized: Packet = serde_json::from_str(&json).unwrap();

    assert_eq!(deserialized.sender, packet.sender);
    assert_eq!(deserialized.signature, packet.signature);
}
