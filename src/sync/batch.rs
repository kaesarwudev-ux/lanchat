use crate::core::protocol::{Packet, Payload, SyncPayload};
use crate::core::PeerId;
use crate::core::sync::VectorClock;
use crate::database::Database;
use crate::storage::Message;
use crate::core::sync::SyncEngine;
use ed25519_dalek::SigningKey;

const BATCH_SIZE: usize = 100;

// handles batch sync requests/responses between peers
pub struct BatchSyncManager {
    database: Database,
    sync_engine: SyncEngine,
    signing_key: SigningKey,
}

impl BatchSyncManager {
    pub fn new(database: Database, sync_engine: SyncEngine, signing_key: SigningKey) -> Self {
        Self {
            database,
            sync_engine,
            signing_key,
        }
    }

    // build a sync request to send to a peer
    pub fn create_sync_request(&self, peer_id: PeerId) -> Result<Packet, Box<dyn std::error::Error>> {
        let payload = Payload::Sync(SyncPayload {
            vector_clock: self.sync_engine.get_local_clock().clone(),
            missing_messages: Vec::new(),
        });

        let packet = Packet::new_signed(peer_id, payload, &self.signing_key)?;
        Ok(packet)
    }

    // figure out what messages the remote peer is missing
    pub fn process_sync_request(
        &self,
        remote_clock: &VectorClock,
    ) -> Result<Vec<Message>, Box<dyn std::error::Error>> {
        let diff = self.sync_engine.compute_difference(remote_clock);

        if diff.are_equal {
            return Ok(Vec::new());
        }

        let mut missing = Vec::new();
        for (peer_id, _from, to) in &diff.local_only {
            let channel_id = peer_id.0.to_string();
            let messages = self.database.get_messages(&channel_id, *to as u32)?;
            for msg in messages {
                if msg.author_id == *peer_id {
                    missing.push(msg);
                }
            }
        }

        missing.truncate(BATCH_SIZE);
        Ok(missing)
    }

    // apply messages we received from a peer
    pub fn process_sync_response(
        &mut self,
        remote_peer: PeerId,
        remote_clock: VectorClock,
        messages: Vec<Message>,
    ) -> Result<usize, Box<dyn std::error::Error>> {
        let mut applied = 0;

        for msg in messages {
            let channel_id = msg.id.0.to_string();
            if let Ok(()) = self.database.insert_message(&msg, &channel_id) {
                applied += 1;
            }
        }

        self.sync_engine.update_peer_clock(remote_peer, remote_clock);

        Ok(applied)
    }

    pub fn sync_engine(&self) -> &SyncEngine {
        &self.sync_engine
    }

    pub fn sync_engine_mut(&mut self) -> &mut SyncEngine {
        &mut self.sync_engine
    }
}
