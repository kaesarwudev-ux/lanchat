use crate::storage::Message;
use crate::core::sync::VectorClock;
use crate::core::PeerId;

pub enum ConflictResolution {
    LastWriterWins,
    VectorClockPriority,
    AppendOnly,
    Manual,
}

// pick the winner when two messages conflict
pub fn resolve_message_conflict(
    local: &Message,
    remote: &Message,
    strategy: ConflictResolution,
) -> Message {
    match strategy {
        ConflictResolution::LastWriterWins | ConflictResolution::VectorClockPriority => {
            if remote.timestamp > local.timestamp {
                remote.clone()
            } else {
                local.clone()
            }
        }
        ConflictResolution::AppendOnly => local.clone(),
        ConflictResolution::Manual => local.clone(),
    }
}

// should we accept this remote message?
pub fn should_accept_remote(
    local_clock: &VectorClock,
    remote_clock: &VectorClock,
    _remote_peer: PeerId,
) -> bool {
    for (peer_id, &remote_count) in remote_clock.entries() {
        let local_count = local_clock.get(peer_id);
        if remote_count > local_count {
            return true;
        }
    }
    false
}

// merge two sorted message lists, dedup by id
pub fn merge_message_lists(
    local: Vec<Message>,
    remote: Vec<Message>,
) -> Vec<Message> {
    let mut merged = Vec::with_capacity(local.len() + remote.len());
    merged.extend(local);
    merged.extend(remote);

    let mut seen = std::collections::HashSet::new();
    merged.retain(|m| seen.insert(m.id));

    merged.sort_by_key(|m| m.timestamp);
    merged
}

pub fn compute_dominance(
    peer_a_clock: &VectorClock,
    peer_b_clock: &VectorClock,
) -> DominanceResult {
    if peer_a_clock.dominates(peer_b_clock) {
        DominanceResult::ADominatesB
    } else if peer_b_clock.dominates(peer_a_clock) {
        DominanceResult::BDominatesA
    } else {
        DominanceResult::Concurrent
    }
}

#[derive(Debug, PartialEq)]
pub enum DominanceResult {
    ADominatesB,
    BDominatesA,
    Concurrent,
}
