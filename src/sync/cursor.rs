use crate::core::PeerId;
use rusqlite::params;
use crate::database::{Database, DbError};

/// Per-channel sync cursor tracking
pub struct SyncCursorManager {
    database: Database,
}

impl SyncCursorManager {
    pub fn new(database: Database) -> Self {
        Self { database }
    }

    /// Get the last synced event ID for a peer in a channel
    pub fn get_cursor(&self, peer_id: &PeerId, channel_id: &str) -> Result<Option<String>, DbError> {
        let conn = self.database.get_conn();
        let mut stmt = conn.prepare(
            "SELECT last_event_id FROM sync_cursors WHERE peer_id = ?1 AND channel_id = ?2",
        )?;

        let mut rows = stmt.query_map(params![peer_id.0.to_string(), channel_id], |row| {
            row.get::<_, Option<String>>(0)
        })?;

        if let Some(row) = rows.next() {
            return Ok(row?);
        }
        Ok(None)
    }

    /// Update the sync cursor for a peer in a channel
    pub fn update_cursor(
        &self,
        peer_id: &PeerId,
        channel_id: &str,
        event_id: &str,
    ) -> Result<(), DbError> {
        let conn = self.database.get_conn();
        let now = chrono::Utc::now().timestamp();
        conn.execute(
            "INSERT INTO sync_cursors (peer_id, channel_id, last_event_id, updated_at)
             VALUES (?1, ?2, ?3, ?4)
             ON CONFLICT(peer_id, channel_id) DO UPDATE SET
                 last_event_id = ?3,
                 updated_at = ?4",
            params![peer_id.0.to_string(), channel_id, event_id, now],
        )?;
        Ok(())
    }

    /// Get all channels that need syncing with a peer
    pub fn get_outdated_channels(&self, peer_id: &PeerId) -> Result<Vec<String>, DbError> {
        let conn = self.database.get_conn();
        let mut stmt = conn.prepare(
            "SELECT DISTINCT channel_id FROM messages
             WHERE channel_id NOT IN (
                 SELECT channel_id FROM sync_cursors WHERE peer_id = ?1
             )",
        )?;

        let channels = stmt.query_map(params![peer_id.0.to_string()], |row| {
            row.get::<_, String>(0)
        })?;

        let mut result = Vec::new();
        for channel in channels {
            result.push(channel?);
        }
        Ok(result)
    }
}
