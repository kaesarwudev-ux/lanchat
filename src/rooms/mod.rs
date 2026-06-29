use crate::core::{RoomId, UserId};

#[derive(Debug, Clone)]
pub struct Room {
    pub room_id: RoomId,
    pub name: String,
    pub description: Option<String>,
    pub topic: Option<String>,
    pub creator_id: Option<UserId>,
}
