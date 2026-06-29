use lanchat::core::sync::VectorClock;
use lanchat::core::PeerId;

#[test]
fn test_vector_clock_increment() {
    let mut clock = VectorClock::new();
    let peer = PeerId(uuid::Uuid::new_v4());

    clock.increment(peer);
    assert_eq!(clock.get(&peer), 1);

    clock.increment(peer);
    assert_eq!(clock.get(&peer), 2);
}

#[test]
fn test_vector_clock_merge() {
    let mut clock_a = VectorClock::new();
    let mut clock_b = VectorClock::new();

    let peer1 = PeerId(uuid::Uuid::new_v4());
    let peer2 = PeerId(uuid::Uuid::new_v4());

    clock_a.increment(peer1);
    clock_a.increment(peer1);

    clock_b.increment(peer1);
    clock_b.increment(peer2);

    clock_a.merge(&clock_b);

    assert_eq!(clock_a.get(&peer1), 2);
    assert_eq!(clock_a.get(&peer2), 1);
}

#[test]
fn test_vector_clock_dominates() {
    let mut clock_a = VectorClock::new();
    let mut clock_b = VectorClock::new();

    let peer = PeerId(uuid::Uuid::new_v4());

    clock_a.increment(peer);
    clock_a.increment(peer);

    clock_b.increment(peer);

    assert!(clock_a.dominates(&clock_b));
    assert!(!clock_b.dominates(&clock_a));
}

#[test]
fn test_vector_clock_concurrent() {
    let mut clock_a = VectorClock::new();
    let mut clock_b = VectorClock::new();

    let peer1 = PeerId(uuid::Uuid::new_v4());
    let peer2 = PeerId(uuid::Uuid::new_v4());

    clock_a.increment(peer1);
    clock_b.increment(peer2);

    assert!(!clock_a.dominates(&clock_b));
    assert!(!clock_b.dominates(&clock_a));
    assert!(clock_a.is_concurrent_with(&clock_b));
}

#[test]
fn test_vector_clock_equal() {
    let mut clock_a = VectorClock::new();
    let mut clock_b = VectorClock::new();

    let peer = PeerId(uuid::Uuid::new_v4());

    clock_a.increment(peer);
    clock_b.increment(peer);

    // Equal clocks: neither dominates the other (no strict greater)
    assert!(!clock_a.dominates(&clock_b));
    assert!(!clock_b.dominates(&clock_a));
}

#[test]
fn test_vector_clock_empty() {
    let clock = VectorClock::new();
    assert_eq!(clock.get(&PeerId(uuid::Uuid::new_v4())), 0);
    assert!(clock.entries().is_empty());
}
