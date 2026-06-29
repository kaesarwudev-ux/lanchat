use super::{Database, DbError};
use crate::core::{MessageId, PeerId, RoomId};
use crate::storage::Message;
use crate::users::{PeerInfo, PresenceState};
use rusqlite::params;
use uuid::Uuid;

impl Database {
    // --- Peers ---

    pub fn insert_or_update_peer(&self, peer: &PeerInfo) -> Result<(), DbError> {
        let conn = self.get_conn();
        let status_str = match peer.presence {
            PresenceState::Online => "online",
            PresenceState::Idle => "idle",
            PresenceState::Busy => "busy",
            PresenceState::Offline => "offline",
        };

        conn.execute(
            "INSERT INTO peers (peer_id, username, display_name, status, last_seen, port, app_version)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7)
             ON CONFLICT(peer_id) DO UPDATE SET
                 username = excluded.username,
                 display_name = excluded.display_name,
                 status = excluded.status,
                 last_seen = excluded.last_seen,
                 port = excluded.port,
                 app_version = excluded.app_version",
            params![
                peer.peer_id.0.to_string(),
                peer.username,
                peer.display_name,
                status_str,
                peer.last_seen,
                peer.tcp_port,
                peer.app_version,
            ],
        )?;
        Ok(())
    }

    pub fn get_peer(&self, peer_id: &PeerId) -> Result<Option<PeerInfo>, DbError> {
        let conn = self.get_conn();
        let mut stmt = conn.prepare(
            "SELECT peer_id, username, display_name, status, last_seen, port, app_version FROM peers WHERE peer_id = ?1",
        )?;

        let peer_iter = stmt.query_map(params![peer_id.0.to_string()], |row| {
            let id_str: String = row.get(0)?;
            let status_str: String = row.get(3)?;

            let presence = match status_str.as_str() {
                "online" => PresenceState::Online,
                "idle" => PresenceState::Idle,
                "busy" => PresenceState::Busy,
                _ => PresenceState::Offline,
            };

            Ok(PeerInfo {
                peer_id: PeerId(Uuid::parse_str(&id_str).unwrap_or_else(|_| Uuid::new_v4())),
                username: row.get(1).unwrap_or_default(),
                display_name: row.get(2)?,
                tcp_port: row.get(5).unwrap_or(0),
                app_version: row.get(6).unwrap_or_default(),
                last_seen: row.get(4)?,
                presence,
            })
        })?;

        if let Some(peer) = peer_iter.into_iter().next() {
            return Ok(Some(peer?));
        }
        Ok(None)
    }

    pub fn get_all_peers(&self) -> Result<Vec<PeerInfo>, DbError> {
        let conn = self.get_conn();
        let mut stmt = conn.prepare(
            "SELECT peer_id, username, display_name, status, last_seen, port, app_version FROM peers ORDER BY display_name",
        )?;

        let peers = stmt.query_map([], |row| {
            let id_str: String = row.get(0)?;
            let status_str: String = row.get(3)?;

            let presence = match status_str.as_str() {
                "online" => PresenceState::Online,
                "idle" => PresenceState::Idle,
                "busy" => PresenceState::Busy,
                _ => PresenceState::Offline,
            };

            Ok(PeerInfo {
                peer_id: PeerId(Uuid::parse_str(&id_str).unwrap_or_else(|_| Uuid::new_v4())),
                username: row.get(1).unwrap_or_default(),
                display_name: row.get(2)?,
                tcp_port: row.get(5).unwrap_or(0),
                app_version: row.get(6).unwrap_or_default(),
                last_seen: row.get(4)?,
                presence,
            })
        })?;

        let mut result = Vec::new();
        for peer in peers {
            result.push(peer?);
        }
        Ok(result)
    }

    // --- Rooms / Channels ---

    pub fn create_room(
        &self,
        room_id: &RoomId,
        name: &str,
        description: &str,
        topic: &str,
        invite_code: &str,
        creator_id: &PeerId,
        is_public: bool,
    ) -> Result<(), DbError> {
        let conn = self.get_conn();
        let now = chrono::Utc::now().timestamp();
        conn.execute(
            "INSERT INTO channels (channel_id, name, description, topic, invite_code, creator_id, created_at, is_public)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8)
             ON CONFLICT(channel_id) DO NOTHING",
            params![
                room_id.0.to_string(),
                name,
                description,
                topic,
                invite_code,
                creator_id.0.to_string(),
                now,
                is_public,
            ],
        )?;

        // Add creator as member
        conn.execute(
            "INSERT INTO channel_members (channel_id, peer_id, role, joined_at)
             VALUES (?1, ?2, 'admin', ?3)
             ON CONFLICT(channel_id, peer_id) DO NOTHING",
            params![room_id.0.to_string(), creator_id.0.to_string(), now],
        )?;

        Ok(())
    }

    pub fn join_room(
        &self,
        room_id: &RoomId,
        peer_id: &PeerId,
    ) -> Result<(), DbError> {
        let conn = self.get_conn();
        let now = chrono::Utc::now().timestamp();
        conn.execute(
            "INSERT INTO channel_members (channel_id, peer_id, role, joined_at)
             VALUES (?1, ?2, 'member', ?3)
             ON CONFLICT(channel_id, peer_id) DO NOTHING",
            params![room_id.0.to_string(), peer_id.0.to_string(), now],
        )?;
        Ok(())
    }

    pub fn leave_room(
        &self,
        room_id: &RoomId,
        peer_id: &PeerId,
    ) -> Result<(), DbError> {
        let conn = self.get_conn();
        conn.execute(
            "DELETE FROM channel_members WHERE channel_id = ?1 AND peer_id = ?2",
            params![room_id.0.to_string(), peer_id.0.to_string()],
        )?;
        Ok(())
    }

    pub fn delete_room(&self, room_id: &RoomId) -> Result<(), DbError> {
        let conn = self.get_conn();
        let channel_id = room_id.0.to_string();
        conn.execute("DELETE FROM messages WHERE channel_id = ?1", params![channel_id])?;
        conn.execute("DELETE FROM reactions WHERE message_id IN (SELECT message_id FROM messages WHERE channel_id = ?1)", params![channel_id])?;
        conn.execute("DELETE FROM pinned_messages WHERE channel_id = ?1", params![channel_id])?;
        conn.execute("DELETE FROM channel_members WHERE channel_id = ?1", params![channel_id])?;
        conn.execute("DELETE FROM channels WHERE channel_id = ?1", params![channel_id])?;
        Ok(())
    }

    pub fn delete_dm_conversation(&self, dm_id: &crate::core::DmId) -> Result<(), DbError> {
        let conn = self.get_conn();
        let channel_id = dm_id.0.to_string();
        conn.execute("DELETE FROM messages WHERE channel_id = ?1", params![channel_id])?;
        conn.execute("DELETE FROM channels WHERE channel_id = ?1", params![channel_id])?;
        conn.execute("DELETE FROM dm_conversations WHERE dm_id = ?1", params![dm_id.0.to_string()])?;
        Ok(())
    }

    pub fn get_room_by_invite_code(&self, invite_code: &str) -> Result<Option<RoomId>, DbError> {
        let conn = self.get_conn();
        let mut stmt = conn.prepare(
            "SELECT channel_id FROM channels WHERE invite_code = ?1",
        )?;

        let mut rows = stmt.query_map(params![invite_code], |row| {
            let id: String = row.get(0)?;
            Ok(RoomId(Uuid::parse_str(&id).unwrap_or_else(|_| Uuid::new_v4())))
        })?;

        if let Some(row) = rows.next() {
            return Ok(Some(row?));
        }
        Ok(None)
    }

    pub fn get_room_members(&self, room_id: &RoomId) -> Result<Vec<PeerId>, DbError> {
        let conn = self.get_conn();
        let mut stmt = conn.prepare(
            "SELECT peer_id FROM channel_members WHERE channel_id = ?1",
        )?;

        let members = stmt.query_map(params![room_id.0.to_string()], |row| {
            let id: String = row.get(0)?;
            Ok(PeerId(Uuid::parse_str(&id).unwrap_or_else(|_| Uuid::new_v4())))
        })?;

        let mut result = Vec::new();
        for member in members {
            result.push(member?);
        }
        Ok(result)
    }

    pub fn get_all_rooms(&self) -> Result<Vec<(RoomId, String, String, String, String, bool)>, DbError> {
        let conn = self.get_conn();
        let mut stmt = conn.prepare(
            "SELECT channel_id, name, description, topic, invite_code, is_public FROM channels WHERE is_direct_message = 0 ORDER BY name",
        )?;

        let rooms = stmt.query_map([], |row| {
            let id: String = row.get(0)?;
            Ok((
                RoomId(Uuid::parse_str(&id).unwrap_or_else(|_| Uuid::new_v4())),
                row.get::<_, String>(1)?,
                row.get::<_, Option<String>>(2)?.unwrap_or_default(),
                row.get::<_, Option<String>>(3)?.unwrap_or_default(),
                row.get::<_, Option<String>>(4)?.unwrap_or_default(),
                row.get::<_, bool>(5)?,
            ))
        })?;

        let mut result = Vec::new();
        for room in rooms {
            result.push(room?);
        }
        Ok(result)
    }

    pub fn update_room_topic(&self, room_id: &RoomId, topic: &str) -> Result<(), DbError> {
        let conn = self.get_conn();
        conn.execute(
            "UPDATE channels SET topic = ?1 WHERE channel_id = ?2",
            params![topic, room_id.0.to_string()],
        )?;
        Ok(())
    }

    pub fn update_room_description(&self, room_id: &RoomId, description: &str) -> Result<(), DbError> {
        let conn = self.get_conn();
        conn.execute(
            "UPDATE channels SET description = ?1 WHERE channel_id = ?2",
            params![description, room_id.0.to_string()],
        )?;
        Ok(())
    }

    pub fn rename_room(&self, room_id: &RoomId, new_name: &str) -> Result<(), DbError> {
        let conn = self.get_conn();
        conn.execute(
            "UPDATE channels SET name = ?1 WHERE channel_id = ?2",
            params![new_name, room_id.0.to_string()],
        )?;
        Ok(())
    }

    // --- DM Conversations ---

    pub fn create_dm_conversation(
        &self,
        dm_id: &crate::core::DmId,
        user_a: &PeerId,
        user_b: &PeerId,
    ) -> Result<(), DbError> {
        let conn = self.get_conn();
        let now = chrono::Utc::now().timestamp();

        // Ensure consistent ordering
        let (a, b) = if user_a.0.to_string() < user_b.0.to_string() {
            (user_a, user_b)
        } else {
            (user_b, user_a)
        };

        conn.execute(
            "INSERT INTO dm_conversations (dm_id, user_a, user_b, created_at)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(dm_id) DO NOTHING",
            params![dm_id.0.to_string(), a.0.to_string(), b.0.to_string(), now],
        )?;

        // Also create a channel for messages
        conn.execute(
            "INSERT INTO channels (channel_id, name, creator_id, created_at, is_direct_message)
             VALUES (?1, ?2, ?3, ?4, 1)
             ON CONFLICT(channel_id) DO NOTHING",
            params![dm_id.0.to_string(), "DM", a.0.to_string(), now],
        )?;

        Ok(())
    }

    pub fn get_dm_conversation(
        &self,
        user_a: &PeerId,
        user_b: &PeerId,
    ) -> Result<Option<crate::core::DmId>, DbError> {
        let conn = self.get_conn();
        let (a, b) = if user_a.0.to_string() < user_b.0.to_string() {
            (user_a, user_b)
        } else {
            (user_b, user_a)
        };

        let mut stmt = conn.prepare(
            "SELECT dm_id FROM dm_conversations WHERE user_a = ?1 AND user_b = ?2",
        )?;

        let mut rows = stmt.query_map(params![a.0.to_string(), b.0.to_string()], |row| {
            let id: String = row.get(0)?;
            Ok(crate::core::DmId(Uuid::parse_str(&id).unwrap_or_else(|_| Uuid::new_v4())))
        })?;

        if let Some(row) = rows.next() {
            return Ok(Some(row?));
        }
        Ok(None)
    }

    pub fn get_all_dms(&self) -> Result<Vec<(crate::core::DmId, PeerId, PeerId)>, DbError> {
        let conn = self.get_conn();
        let mut stmt = conn.prepare(
            "SELECT dm_id, user_a, user_b FROM dm_conversations ORDER BY last_message_at DESC",
        )?;

        let dms = stmt.query_map([], |row| {
            let id: String = row.get(0)?;
            let a: String = row.get(1)?;
            let b: String = row.get(2)?;
            Ok((
                crate::core::DmId(Uuid::parse_str(&id).unwrap_or_else(|_| Uuid::new_v4())),
                PeerId(Uuid::parse_str(&a).unwrap_or_else(|_| Uuid::new_v4())),
                PeerId(Uuid::parse_str(&b).unwrap_or_else(|_| Uuid::new_v4())),
            ))
        })?;

        let mut result = Vec::new();
        for dm in dms {
            result.push(dm?);
        }
        Ok(result)
    }

    // --- Messages ---

    pub fn insert_message(&self, message: &Message, channel_id: &str) -> Result<(), DbError> {
        let conn = self.get_conn();

        conn.execute(
            "INSERT INTO messages (message_id, channel_id, author_id, content, timestamp, is_delivered, is_edited, is_deleted, reply_to_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6, ?7, ?8, ?9)
             ON CONFLICT(message_id) DO NOTHING",
            params![
                message.id.0.to_string(),
                channel_id,
                message.author_id.0.to_string(),
                message.content,
                message.timestamp,
                message.is_delivered,
                message.is_edited,
                message.is_deleted,
                message.reply_to.as_ref().map(|r| r.0.to_string()),
            ],
        )?;
        Ok(())
    }

    pub fn get_messages(&self, channel_id: &str, limit: u32) -> Result<Vec<Message>, DbError> {
        let conn = self.get_conn();
        let mut stmt = conn.prepare(
            "SELECT message_id, author_id, content, timestamp, is_delivered, is_edited, is_deleted, reply_to_id
             FROM messages
             WHERE channel_id = ?1 AND is_deleted = 0
             ORDER BY timestamp DESC
             LIMIT ?2",
        )?;

        let msg_iter = stmt.query_map(params![channel_id, limit], |row| {
            let msg_id_str: String = row.get(0)?;
            let auth_id_str: String = row.get(1)?;
            let reply_to: Option<String> = row.get(7)?;

            Ok(Message {
                id: MessageId(Uuid::parse_str(&msg_id_str).unwrap_or_else(|_| Uuid::new_v4())),
                author_id: PeerId(Uuid::parse_str(&auth_id_str).unwrap_or_else(|_| Uuid::new_v4())),
                content: row.get(2)?,
                timestamp: row.get(3)?,
                is_delivered: row.get(4)?,
                is_edited: row.get(5).unwrap_or(false),
                is_deleted: row.get(6).unwrap_or(false),
                reply_to: reply_to.and_then(|r| Uuid::parse_str(&r).ok().map(MessageId)),
            })
        })?;

        let mut messages = Vec::new();
        for msg in msg_iter {
            messages.push(msg?);
        }

        // Reverse to get chronological order since we queried DESC
        messages.reverse();
        Ok(messages)
    }

    pub fn get_message_by_id(&self, message_id: &MessageId) -> Result<Option<Message>, DbError> {
        let conn = self.get_conn();
        let mut stmt = conn.prepare(
            "SELECT message_id, author_id, content, timestamp, is_delivered, is_edited, is_deleted, reply_to_id
             FROM messages WHERE message_id = ?1",
        )?;

        let mut rows = stmt.query_map(params![message_id.0.to_string()], |row| {
            let msg_id_str: String = row.get(0)?;
            let auth_id_str: String = row.get(1)?;
            let reply_to: Option<String> = row.get(7)?;

            Ok(Message {
                id: MessageId(Uuid::parse_str(&msg_id_str).unwrap_or_else(|_| Uuid::new_v4())),
                author_id: PeerId(Uuid::parse_str(&auth_id_str).unwrap_or_else(|_| Uuid::new_v4())),
                content: row.get(2)?,
                timestamp: row.get(3)?,
                is_delivered: row.get(4)?,
                is_edited: row.get(5).unwrap_or(false),
                is_deleted: row.get(6).unwrap_or(false),
                reply_to: reply_to.and_then(|r| Uuid::parse_str(&r).ok().map(MessageId)),
            })
        })?;

        if let Some(row) = rows.next() {
            return Ok(Some(row?));
        }
        Ok(None)
    }

    pub fn edit_message(&self, message_id: &MessageId, new_content: &str) -> Result<(), DbError> {
        let conn = self.get_conn();
        let now = chrono::Utc::now().timestamp();

        // Save old content to edits table
        let old_content: String = conn.query_row(
            "SELECT content FROM messages WHERE message_id = ?1",
            params![message_id.0.to_string()],
            |row| row.get(0),
        ).unwrap_or_default();

        conn.execute(
            "INSERT INTO message_edits (edit_id, message_id, old_content, edited_at)
             VALUES (?1, ?2, ?3, ?4)",
            params![Uuid::new_v4().to_string(), message_id.0.to_string(), old_content, now],
        )?;

        conn.execute(
            "UPDATE messages SET content = ?1, is_edited = 1 WHERE message_id = ?2",
            params![new_content, message_id.0.to_string()],
        )?;
        Ok(())
    }

    pub fn delete_message(&self, message_id: &MessageId) -> Result<(), DbError> {
        let conn = self.get_conn();
        conn.execute(
            "UPDATE messages SET is_deleted = 1 WHERE message_id = ?1",
            params![message_id.0.to_string()],
        )?;
        Ok(())
    }

    pub fn search_messages(&self, query: &str, limit: u32) -> Result<Vec<(Message, String)>, DbError> {
        let conn = self.get_conn();
        let search_pattern = format!("%{}%", query);
        let mut stmt = conn.prepare(
            "SELECT m.message_id, m.author_id, m.content, m.timestamp, m.is_delivered, m.is_edited, m.is_deleted, m.reply_to_id, m.channel_id
             FROM messages m
             WHERE m.content LIKE ?1 AND m.is_deleted = 0
             ORDER BY m.timestamp DESC
             LIMIT ?2",
        )?;

        let msg_iter = stmt.query_map(params![search_pattern, limit], |row| {
            let msg_id_str: String = row.get(0)?;
            let auth_id_str: String = row.get(1)?;
            let channel_id: String = row.get(8)?;
            let reply_to: Option<String> = row.get(7)?;

            Ok((Message {
                id: MessageId(Uuid::parse_str(&msg_id_str).unwrap_or_else(|_| Uuid::new_v4())),
                author_id: PeerId(Uuid::parse_str(&auth_id_str).unwrap_or_else(|_| Uuid::new_v4())),
                content: row.get(2)?,
                timestamp: row.get(3)?,
                is_delivered: row.get(4)?,
                is_edited: row.get(5).unwrap_or(false),
                is_deleted: row.get(6).unwrap_or(false),
                reply_to: reply_to.and_then(|r| Uuid::parse_str(&r).ok().map(MessageId)),
            }, channel_id))
        })?;

        let mut messages = Vec::new();
        for msg in msg_iter {
            messages.push(msg?);
        }
        messages.reverse();
        Ok(messages)
    }

    // --- Reactions ---

    pub fn add_reaction(&self, message_id: &MessageId, user_id: &PeerId, emoji: &str) -> Result<(), DbError> {
        let conn = self.get_conn();
        let now = chrono::Utc::now().timestamp();
        conn.execute(
            "INSERT INTO reactions (reaction_id, message_id, user_id, emoji, timestamp)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(message_id, user_id, emoji) DO NOTHING",
            params![Uuid::new_v4().to_string(), message_id.0.to_string(), user_id.0.to_string(), emoji, now],
        )?;
        Ok(())
    }

    pub fn remove_reaction(&self, message_id: &MessageId, user_id: &PeerId, emoji: &str) -> Result<(), DbError> {
        let conn = self.get_conn();
        conn.execute(
            "DELETE FROM reactions WHERE message_id = ?1 AND user_id = ?2 AND emoji = ?3",
            params![message_id.0.to_string(), user_id.0.to_string(), emoji],
        )?;
        Ok(())
    }

    pub fn get_reactions(&self, message_id: &MessageId) -> Result<Vec<(String, usize)>, DbError> {
        let conn = self.get_conn();
        let mut stmt = conn.prepare(
            "SELECT emoji, COUNT(*) as cnt FROM reactions WHERE message_id = ?1 GROUP BY emoji",
        )?;

        let reactions = stmt.query_map(params![message_id.0.to_string()], |row| {
            Ok((row.get::<_, String>(0)?, row.get::<_, usize>(1)?))
        })?;

        let mut result = Vec::new();
        for reaction in reactions {
            result.push(reaction?);
        }
        Ok(result)
    }

    // --- Pinned Messages ---

    pub fn pin_message(&self, channel_id: &str, message_id: &MessageId, pinned_by: &PeerId) -> Result<(), DbError> {
        let conn = self.get_conn();
        let now = chrono::Utc::now().timestamp();
        conn.execute(
            "INSERT INTO pinned_messages (pin_id, channel_id, message_id, pinned_by, pinned_at)
             VALUES (?1, ?2, ?3, ?4, ?5)
             ON CONFLICT(channel_id, message_id) DO NOTHING",
            params![Uuid::new_v4().to_string(), channel_id, message_id.0.to_string(), pinned_by.0.to_string(), now],
        )?;
        Ok(())
    }

    pub fn unpin_message(&self, channel_id: &str, message_id: &MessageId) -> Result<(), DbError> {
        let conn = self.get_conn();
        conn.execute(
            "DELETE FROM pinned_messages WHERE channel_id = ?1 AND message_id = ?2",
            params![channel_id, message_id.0.to_string()],
        )?;
        Ok(())
    }

    pub fn get_pinned_messages(&self, channel_id: &str) -> Result<Vec<MessageId>, DbError> {
        let conn = self.get_conn();
        let mut stmt = conn.prepare(
            "SELECT message_id FROM pinned_messages WHERE channel_id = ?1",
        )?;

        let pins = stmt.query_map(params![channel_id], |row| {
            let id: String = row.get(0)?;
            Ok(MessageId(Uuid::parse_str(&id).unwrap_or_else(|_| Uuid::new_v4())))
        })?;

        let mut result = Vec::new();
        for pin in pins {
            result.push(pin?);
        }
        Ok(result)
    }

    // --- Drafts ---

    pub fn save_draft(&self, user_id: &str, channel_id: &str, content: &str) -> Result<(), DbError> {
        let conn = self.get_conn();
        let now = chrono::Utc::now().timestamp();
        conn.execute(
            "INSERT INTO drafts (user_id, channel_id, content, updated_at)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(user_id, channel_id) DO UPDATE SET content = ?3, updated_at = ?4",
            params![user_id, channel_id, content, now],
        )?;
        Ok(())
    }

    pub fn get_draft(&self, user_id: &str, channel_id: &str) -> Result<Option<String>, DbError> {
        let conn = self.get_conn();
        let mut stmt = conn.prepare(
            "SELECT content FROM drafts WHERE user_id = ?1 AND channel_id = ?2",
        )?;

        let mut rows = stmt.query_map(params![user_id, channel_id], |row| {
            row.get::<_, String>(0)
        })?;

        if let Some(row) = rows.next() {
            return Ok(Some(row?));
        }
        Ok(None)
    }

    pub fn delete_draft(&self, user_id: &str, channel_id: &str) -> Result<(), DbError> {
        let conn = self.get_conn();
        conn.execute(
            "DELETE FROM drafts WHERE user_id = ?1 AND channel_id = ?2",
            params![user_id, channel_id],
        )?;
        Ok(())
    }

    // --- Settings ---

    pub fn set_setting(&self, key: &str, value: &str) -> Result<(), DbError> {
        let conn = self.get_conn();
        let now = chrono::Utc::now().timestamp();
        conn.execute(
            "INSERT INTO settings (key, value, updated_at)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(key) DO UPDATE SET value = ?2, updated_at = ?3",
            params![key, value, now],
        )?;
        Ok(())
    }

    pub fn get_setting(&self, key: &str) -> Result<Option<String>, DbError> {
        let conn = self.get_conn();
        let mut stmt = conn.prepare("SELECT value FROM settings WHERE key = ?1")?;
        let mut rows = stmt.query_map(params![key], |row| row.get::<_, String>(0))?;
        if let Some(row) = rows.next() {
            return Ok(Some(row?));
        }
        Ok(None)
    }

    // --- Favorites ---

    pub fn add_favorite(&self, user_id: &str, channel_id: &str) -> Result<(), DbError> {
        let conn = self.get_conn();
        let now = chrono::Utc::now().timestamp();
        conn.execute(
            "INSERT INTO favorites (user_id, channel_id, added_at)
             VALUES (?1, ?2, ?3)
             ON CONFLICT(user_id, channel_id) DO NOTHING",
            params![user_id, channel_id, now],
        )?;
        Ok(())
    }

    pub fn remove_favorite(&self, user_id: &str, channel_id: &str) -> Result<(), DbError> {
        let conn = self.get_conn();
        conn.execute(
            "DELETE FROM favorites WHERE user_id = ?1 AND channel_id = ?2",
            params![user_id, channel_id],
        )?;
        Ok(())
    }

    pub fn get_favorites(&self, user_id: &str) -> Result<Vec<RoomId>, DbError> {
        let conn = self.get_conn();
        let mut stmt = conn.prepare(
            "SELECT channel_id FROM favorites WHERE user_id = ?1 ORDER BY added_at",
        )?;

        let favs = stmt.query_map(params![user_id], |row| {
            let id: String = row.get(0)?;
            Ok(RoomId(Uuid::parse_str(&id).unwrap_or_else(|_| Uuid::new_v4())))
        })?;

        let mut result = Vec::new();
        for fav in favs {
            result.push(fav?);
        }
        Ok(result)
    }

    // --- Event Log (for sync) ---

    pub fn append_event(
        &self,
        event_id: &str,
        event_type: &str,
        payload: &str,
        channel_id: Option<&str>,
        author_id: Option<&str>,
    ) -> Result<(), DbError> {
        let conn = self.get_conn();
        let now = chrono::Utc::now().timestamp();
        conn.execute(
            "INSERT INTO event_log (event_id, event_type, payload, timestamp, channel_id, author_id)
             VALUES (?1, ?2, ?3, ?4, ?5, ?6)
             ON CONFLICT(event_id) DO NOTHING",
            params![event_id, event_type, payload, now, channel_id, author_id],
        )?;
        Ok(())
    }

    pub fn get_events_since(
        &self,
        since_timestamp: i64,
        limit: u32,
    ) -> Result<Vec<(String, String, String, i64)>, DbError> {
        let conn = self.get_conn();
        let mut stmt = conn.prepare(
            "SELECT event_id, event_type, payload, timestamp FROM event_log
             WHERE timestamp > ?1
             ORDER BY timestamp ASC
             LIMIT ?2",
        )?;

        let events = stmt.query_map(params![since_timestamp, limit], |row| {
            Ok((
                row.get::<_, String>(0)?,
                row.get::<_, String>(1)?,
                row.get::<_, String>(2)?,
                row.get::<_, i64>(3)?,
            ))
        })?;

        let mut result = Vec::new();
        for event in events {
            result.push(event?);
        }
        Ok(result)
    }
}
