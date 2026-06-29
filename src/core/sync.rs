use crate::core::PeerId;
use serde::{Deserialize, Serialize};
use std::collections::HashMap;

// vector clock for ordering events across peers
#[derive(Debug, Clone, Serialize, Deserialize, Default, PartialEq, Eq)]
pub struct VectorClock {
    clocks: HashMap<PeerId, u64>,
}

impl VectorClock {
    pub fn new() -> Self {
        Self::default()
    }

    // bump the clock for this peer
    pub fn increment(&mut self, peer_id: PeerId) {
        let count = self.clocks.entry(peer_id).or_insert(0);
        *count += 1;
    }

    // take the max of each component when merging
    pub fn merge(&mut self, other: &VectorClock) {
        for (peer_id, &other_count) in &other.clocks {
            let my_count = self.clocks.entry(*peer_id).or_insert(0);
            if other_count > *my_count {
                *my_count = other_count;
            }
        }
    }

    // does this clock happen-after the other?
    pub fn dominates(&self, other: &VectorClock) -> bool {
        let mut strict_greater = false;

        for (peer_id, &other_count) in &other.clocks {
            let my_count = self.clocks.get(peer_id).copied().unwrap_or(0);
            if my_count < other_count {
                return false;
            } else if my_count > other_count {
                strict_greater = true;
            }
        }

        for (peer_id, &my_count) in &self.clocks {
            if !other.clocks.contains_key(peer_id) && my_count > 0 {
                strict_greater = true;
            }
        }

        strict_greater
    }

    // neither dominates = concurrent events
    pub fn is_concurrent_with(&self, other: &VectorClock) -> bool {
        !self.dominates(other) && !other.dominates(self)
    }

    pub fn get(&self, peer_id: &PeerId) -> u64 {
        self.clocks.get(peer_id).copied().unwrap_or(0)
    }

    pub fn entries(&self) -> &HashMap<PeerId, u64> {
        &self.clocks
    }
}

// keeps local state in sync with peers using anti-entropy
pub struct SyncEngine {
    local_clock: VectorClock,
    peer_clocks: HashMap<PeerId, VectorClock>,
}

impl Default for SyncEngine {
    fn default() -> Self {
        Self::new()
    }
}

impl SyncEngine {
    pub fn new() -> Self {
        Self {
            local_clock: VectorClock::new(),
            peer_clocks: HashMap::new(),
        }
    }

    pub fn get_local_clock(&self) -> &VectorClock {
        &self.local_clock
    }

    pub fn increment_local(&mut self, local_peer: PeerId) {
        self.local_clock.increment(local_peer);
    }

    pub fn update_peer_clock(&mut self, peer_id: PeerId, clock: VectorClock) {
        self.local_clock.merge(&clock);
        self.peer_clocks.insert(peer_id, clock);
    }

    // figure out what events the peer has that we don't (and vice versa)
    pub fn compute_difference(&self, peer_clock: &VectorClock) -> DifferenceResult {
        let mut local_only = Vec::new();
        let mut peer_only = Vec::new();

        for (peer_id, &local_count) in self.local_clock.entries() {
            let peer_count = peer_clock.get(peer_id);
            if local_count > peer_count {
                local_only.push((*peer_id, peer_count + 1, local_count));
            }
        }

        for (peer_id, &peer_count) in peer_clock.entries() {
            let local_count = self.local_clock.get(peer_id);
            if peer_count > local_count {
                peer_only.push((*peer_id, local_count + 1, peer_count));
            }
        }

        let are_equal = local_only.is_empty() && peer_only.is_empty();

        DifferenceResult {
            local_only,
            peer_only,
            are_equal,
        }
    }
}

#[derive(Debug)]
pub struct DifferenceResult {
    pub local_only: Vec<(PeerId, u64, u64)>,
    pub peer_only: Vec<(PeerId, u64, u64)>,
    pub are_equal: bool,
}
