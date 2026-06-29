use crate::core::{DmId, UserId};

#[derive(Debug, Clone)]
pub struct DmConversation {
    pub dm_id: DmId,
    pub user_a: UserId,
    pub user_b: UserId,
}
