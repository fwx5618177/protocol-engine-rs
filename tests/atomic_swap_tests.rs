use protocol_rust::atomic_swap::{HTLC, AtomicSwapStateMachine};
use protocol_rust::atomic_swap::types::*;

// ============ HTLC Tests ============

#[test]
fn test_verify_secret() {
    let secret = [42u8; 32];
    let hash = HTLC::hash_secret(&secret);

    assert!(HTLC::verify_secret(&secret, &hash));

    let wrong_secret = [43u8; 32];
    assert!(!HTLC::verify_secret(&wrong_secret, &hash));
}

#[test]
fn test_is_expired() {
    let timelock = 1000u64;

    assert!(!HTLC::is_expired(999, timelock));
    assert!(HTLC::is_expired(1000, timelock));
    assert!(HTLC::is_expired(1001, timelock));
}

#[test]
fn test_safe_timelock() {
    let base = 1000u64;
    let safe = HTLC::calculate_safe_timelock(base, 10);

    assert_eq!(safe, 990);
}

#[test]
fn test_generate_secret() {
    let secret1 = HTLC::generate_secret();
    let secret2 = HTLC::generate_secret();

    // 概率上不应该相等
    assert_ne!(secret1, secret2);
}

// ============ AtomicSwapStateMachine Tests ============

fn create_test_addresses() -> (Address, Address) {
    (
        Address::new([1u8; 20]),
        Address::new([2u8; 20]),
    )
}

#[test]
fn test_initialize_swap() {
    let mut sm = AtomicSwapStateMachine::new();
    let (initiator, participant) = create_test_addresses();
    let secret = [42u8; 32];

    let swap_id = sm.initialize(
        initiator,
        participant,
        1000,
        2000,
        &secret,
        1000,
    ).unwrap();

    let swap = sm.get_swap(swap_id).unwrap();
    assert_eq!(swap.state, SwapState::Initialized);
    assert_eq!(swap.amount_a, 1000);
}

#[test]
fn test_state_transitions() {
    let mut sm = AtomicSwapStateMachine::new();
    let (initiator, participant) = create_test_addresses();
    let secret = [42u8; 32];

    let swap_id = sm.initialize(
        initiator,
        participant,
        1000,
        2000,
        &secret,
        1000,
    ).unwrap();

    // 转移到 LockedA
    assert!(sm.lock_chain_a(swap_id).is_ok());
    assert_eq!(sm.get_swap(swap_id).unwrap().state, SwapState::LockedA);

    // 转移到 LockedB
    assert!(sm.lock_chain_b(swap_id).is_ok());
    assert_eq!(sm.get_swap(swap_id).unwrap().state, SwapState::LockedB);

    // 完成交换
    assert!(sm.complete(swap_id, &secret, 500).is_ok());
    assert_eq!(sm.get_swap(swap_id).unwrap().state, SwapState::Completed);
}

#[test]
fn test_invalid_secret() {
    let mut sm = AtomicSwapStateMachine::new();
    let (initiator, participant) = create_test_addresses();
    let secret = [42u8; 32];

    let swap_id = sm.initialize(
        initiator,
        participant,
        1000,
        2000,
        &secret,
        1000,
    ).unwrap();

    sm.lock_chain_a(swap_id).unwrap();
    sm.lock_chain_b(swap_id).unwrap();

    let wrong_secret = [43u8; 32];
    assert!(sm.complete(swap_id, &wrong_secret, 500).is_err());
}
