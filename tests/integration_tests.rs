use lanchat::database::Database;
use lanchat::core::{PeerId, RoomId, MessageId};
use lanchat::storage::Message;
use lanchat::users::{PeerInfo, PresenceState};

fn setup_db() -> Database {
    Database::new(None).unwrap()
}

fn make_peer(id: &str) -> PeerInfo {
    let uuid = uuid::Uuid::parse_str(id).unwrap();
    PeerInfo {
        peer_id: PeerId(uuid),
        username: format!("user_{}", &id[..8]),
        display_name: format!("User {}", &id[..8]),
        tcp_port: 8080,
        app_version: "0.1.0".to_string(),
        last_seen: chrono::Utc::now().timestamp(),
        presence: PresenceState::Online,
    }
}

#[test]
fn test_database_peer_crud() {
    let db = setup_db();
    let peer = make_peer("550e8400-e29b-41d4-a716-446655440000");

    db.insert_or_update_peer(&peer).unwrap();

    let loaded = db.get_peer(&peer.peer_id).unwrap();
    assert!(loaded.is_some());
    let loaded = loaded.unwrap();
    assert_eq!(loaded.display_name, peer.display_name);
    assert_eq!(loaded.username, peer.username);
}

#[test]
fn test_database_room_crud() {
    let db = setup_db();
    let room_id = RoomId(uuid::Uuid::new_v4());
    let creator_id = PeerId(uuid::Uuid::new_v4());

    // Insert creator as peer first
    let creator_peer = PeerInfo {
        peer_id: creator_id,
        username: "creator".to_string(),
        display_name: "Creator".to_string(),
        tcp_port: 8080,
        app_version: "0.1.0".to_string(),
        last_seen: chrono::Utc::now().timestamp(),
        presence: PresenceState::Online,
    };
    db.insert_or_update_peer(&creator_peer).unwrap();

    db.create_room(
        &room_id,
        "Test Room",
        "A test room",
        "Testing",
        "TEST-ABCD",
        &creator_id,
        true,
    ).unwrap();

    // Join room
    db.join_room(&room_id, &creator_id).unwrap();

    // Get room members
    let members = db.get_room_members(&room_id).unwrap();
    assert_eq!(members.len(), 1);
    assert_eq!(members[0], creator_id);

    // Find by invite code
    let found_id = db.get_room_by_invite_code("TEST-ABCD").unwrap();
    assert!(found_id.is_some());
    assert_eq!(found_id.unwrap(), room_id);
}

#[test]
fn test_database_message_crud() {
    let db = setup_db();
    let room_id = RoomId(uuid::Uuid::new_v4());
    let creator_id = PeerId(uuid::Uuid::new_v4());
    let author_id = PeerId(uuid::Uuid::new_v4());

    // Insert peers
    db.insert_or_update_peer(&PeerInfo {
        peer_id: creator_id, username: "creator".into(), display_name: "Creator".into(),
        tcp_port: 8080, app_version: "0.1.0".into(), last_seen: chrono::Utc::now().timestamp(),
        presence: PresenceState::Online,
    }).unwrap();
    db.insert_or_update_peer(&PeerInfo {
        peer_id: author_id, username: "author".into(), display_name: "Author".into(),
        tcp_port: 8080, app_version: "0.1.0".into(), last_seen: chrono::Utc::now().timestamp(),
        presence: PresenceState::Online,
    }).unwrap();

    // Create room
    db.create_room(&room_id, "Test", "", "", "INV-1234", &creator_id, true).unwrap();

    // Insert message
    let msg = Message {
        id: MessageId(uuid::Uuid::new_v4()),
        author_id,
        content: "Hello, world!".to_string(),
        timestamp: chrono::Utc::now().timestamp(),
        is_delivered: true,
        is_edited: false,
        is_deleted: false,
        reply_to: None,
    };

    db.insert_message(&msg, &room_id.0.to_string()).unwrap();

    // Get messages
    let messages = db.get_messages(&room_id.0.to_string(), 10).unwrap();
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0].content, "Hello, world!");
    assert_eq!(messages[0].author_id, author_id);
}

#[test]
fn test_database_reactions() {
    let db = setup_db();
    let msg_id = MessageId(uuid::Uuid::new_v4());
    let user_id = PeerId(uuid::Uuid::new_v4());
    let room_id = RoomId(uuid::Uuid::new_v4());
    let author_id = PeerId(uuid::Uuid::new_v4());

    // Insert peers
    db.insert_or_update_peer(&PeerInfo {
        peer_id: user_id, username: "user".into(), display_name: "User".into(),
        tcp_port: 8080, app_version: "0.1.0".into(), last_seen: chrono::Utc::now().timestamp(),
        presence: PresenceState::Online,
    }).unwrap();
    db.insert_or_update_peer(&PeerInfo {
        peer_id: author_id, username: "author".into(), display_name: "Author".into(),
        tcp_port: 8080, app_version: "0.1.0".into(), last_seen: chrono::Utc::now().timestamp(),
        presence: PresenceState::Online,
    }).unwrap();

    // Create room and message (required for FK)
    db.create_room(&room_id, "React", "", "", "REACT-0000", &author_id, true).unwrap();
    let msg = Message {
        id: msg_id, author_id, content: "React to me".to_string(),
        timestamp: chrono::Utc::now().timestamp(), is_delivered: true,
        is_edited: false, is_deleted: false, reply_to: None,
    };
    db.insert_message(&msg, &room_id.0.to_string()).unwrap();

    // Add reaction
    db.add_reaction(&msg_id, &user_id, "👍").unwrap();

    // Get reactions
    let reactions = db.get_reactions(&msg_id).unwrap();
    assert_eq!(reactions.len(), 1);
    assert_eq!(reactions[0].0, "👍");
    assert_eq!(reactions[0].1, 1);

    // Remove reaction
    db.remove_reaction(&msg_id, &user_id, "👍").unwrap();
    let reactions = db.get_reactions(&msg_id).unwrap();
    assert!(reactions.is_empty());
}

#[test]
fn test_database_dm_conversations() {
    let db = setup_db();
    let user_a = PeerId(uuid::Uuid::new_v4());
    let user_b = PeerId(uuid::Uuid::new_v4());
    let dm_id = lanchat::core::DmId(uuid::Uuid::new_v4());

    // Insert peers
    db.insert_or_update_peer(&PeerInfo {
        peer_id: user_a, username: "usera".into(), display_name: "User A".into(),
        tcp_port: 8080, app_version: "0.1.0".into(), last_seen: chrono::Utc::now().timestamp(),
        presence: PresenceState::Online,
    }).unwrap();
    db.insert_or_update_peer(&PeerInfo {
        peer_id: user_b, username: "userb".into(), display_name: "User B".into(),
        tcp_port: 8080, app_version: "0.1.0".into(), last_seen: chrono::Utc::now().timestamp(),
        presence: PresenceState::Online,
    }).unwrap();

    // Create DM
    db.create_dm_conversation(&dm_id, &user_a, &user_b).unwrap();

    // Find DM
    let found = db.get_dm_conversation(&user_a, &user_b).unwrap();
    assert!(found.is_some());
    assert_eq!(found.unwrap(), dm_id);

    // Find in reverse order
    let found = db.get_dm_conversation(&user_b, &user_a).unwrap();
    assert!(found.is_some());
}

#[test]
fn test_database_search_messages() {
    let db = setup_db();
    let room_id = RoomId(uuid::Uuid::new_v4());
    let author_id = PeerId(uuid::Uuid::new_v4());

    db.insert_or_update_peer(&PeerInfo {
        peer_id: author_id, username: "author".into(), display_name: "Author".into(),
        tcp_port: 8080, app_version: "0.1.0".into(), last_seen: chrono::Utc::now().timestamp(),
        presence: PresenceState::Online,
    }).unwrap();

    db.create_room(&room_id, "Search", "", "", "SRCH-0000", &author_id, true).unwrap();

    let msg1 = Message {
        id: MessageId(uuid::Uuid::new_v4()),
        author_id,
        content: "Hello, this is a test message".to_string(),
        timestamp: chrono::Utc::now().timestamp(),
        is_delivered: true,
        is_edited: false,
        is_deleted: false,
        reply_to: None,
    };

    let msg2 = Message {
        id: MessageId(uuid::Uuid::new_v4()),
        author_id,
        content: "Another message about rust programming".to_string(),
        timestamp: chrono::Utc::now().timestamp(),
        is_delivered: true,
        is_edited: false,
        is_deleted: false,
        reply_to: None,
    };

    db.insert_message(&msg1, &room_id.0.to_string()).unwrap();
    db.insert_message(&msg2, &room_id.0.to_string()).unwrap();

    // Search for "test"
    let results = db.search_messages("test", 10).unwrap();
    assert_eq!(results.len(), 1);
    assert!(results[0].0.content.contains("test"));

    // Search for "rust"
    let results = db.search_messages("rust", 10).unwrap();
    assert_eq!(results.len(), 1);
    assert!(results[0].0.content.contains("rust"));
}

#[test]
fn test_database_settings() {
    let db = setup_db();

    db.set_setting("theme", "tokyo_night").unwrap();
    db.set_setting("compact", "true").unwrap();

    let theme = db.get_setting("theme").unwrap();
    assert_eq!(theme, Some("tokyo_night".to_string()));

    let compact = db.get_setting("compact").unwrap();
    assert_eq!(compact, Some("true".to_string()));

    // Update
    db.set_setting("theme", "catppuccin").unwrap();
    let theme = db.get_setting("theme").unwrap();
    assert_eq!(theme, Some("catppuccin".to_string()));
}

#[test]
fn test_database_favorites() {
    let db = setup_db();
    let user_id = "test-user-123";
    let room_id = RoomId(uuid::Uuid::new_v4());

    db.add_favorite(user_id, &room_id.0.to_string()).unwrap();

    let favorites = db.get_favorites(user_id).unwrap();
    assert_eq!(favorites.len(), 1);
    assert_eq!(favorites[0], room_id);

    // Remove favorite
    db.remove_favorite(user_id, &room_id.0.to_string()).unwrap();
    let favorites = db.get_favorites(user_id).unwrap();
    assert!(favorites.is_empty());
}

#[test]
fn test_database_drafts() {
    let db = setup_db();
    let user_id = "test-user";
    let channel_id = "test-channel";

    db.save_draft(user_id, channel_id, "Draft message").unwrap();

    let draft = db.get_draft(user_id, channel_id).unwrap();
    assert_eq!(draft, Some("Draft message".to_string()));

    // Update draft
    db.save_draft(user_id, channel_id, "Updated draft").unwrap();
    let draft = db.get_draft(user_id, channel_id).unwrap();
    assert_eq!(draft, Some("Updated draft".to_string()));

    // Delete draft
    db.delete_draft(user_id, channel_id).unwrap();
    let draft = db.get_draft(user_id, channel_id).unwrap();
    assert!(draft.is_none());
}

#[test]
fn test_database_edit_message() {
    let db = setup_db();
    let msg_id = MessageId(uuid::Uuid::new_v4());
    let author_id = PeerId(uuid::Uuid::new_v4());
    let room_id = RoomId(uuid::Uuid::new_v4());

    db.insert_or_update_peer(&PeerInfo {
        peer_id: author_id, username: "author".into(), display_name: "Author".into(),
        tcp_port: 8080, app_version: "0.1.0".into(), last_seen: chrono::Utc::now().timestamp(),
        presence: PresenceState::Online,
    }).unwrap();

    db.create_room(&room_id, "Edit", "", "", "EDIT-0000", &author_id, true).unwrap();

    let msg = Message {
        id: msg_id,
        author_id,
        content: "Original content".to_string(),
        timestamp: chrono::Utc::now().timestamp(),
        is_delivered: true,
        is_edited: false,
        is_deleted: false,
        reply_to: None,
    };

    db.insert_message(&msg, &room_id.0.to_string()).unwrap();

    // Edit message
    db.edit_message(&msg_id, "Edited content").unwrap();

    let messages = db.get_messages(&room_id.0.to_string(), 10).unwrap();
    assert_eq!(messages.len(), 1);
    assert_eq!(messages[0].content, "Edited content");
    assert!(messages[0].is_edited);
}
