use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId, Throughput};
use protocol_rust::atomic_swap::*;

fn benchmark_secret_generation(c: &mut Criterion) {
    c.bench_function("secret_generation", |b| {
        b.iter(|| {
            black_box(HTLC::generate_secret())
        });
    });
}

fn benchmark_secret_hashing(c: &mut Criterion) {
    let secret = HTLC::generate_secret();
    
    c.bench_function("secret_hashing", |b| {
        b.iter(|| {
            black_box(HTLC::hash_secret(&secret))
        });
    });
}

fn benchmark_secret_verification(c: &mut Criterion) {
    let secret = HTLC::generate_secret();
    let hash = HTLC::hash_secret(&secret);
    
    c.bench_function("secret_verification", |b| {
        b.iter(|| {
            black_box(HTLC::verify_secret(&secret, &hash))
        });
    });
}

fn benchmark_swap_state_transitions(c: &mut Criterion) {
    let mut group = c.benchmark_group("swap_state_transitions");
    
    for swap_count in [10, 100, 1000].iter() {
        group.throughput(Throughput::Elements(*swap_count as u64));
        group.bench_with_input(
            BenchmarkId::new("initialize_swaps", swap_count),
            swap_count,
            |b, &swap_count| {
                b.iter(|| {
                    let mut sm = AtomicSwapStateMachine::new();
                    let initiator = Address::new([1u8; 20]);
                    let participant = Address::new([2u8; 20]);
                    
                    for i in 0..swap_count {
                        let secret = HTLC::generate_secret();
                        let _ = sm.initialize(
                            initiator.clone(),
                            participant.clone(),
                            1000,
                            2,
                            &secret,
                            1000 + i,
                        );
                    }
                    black_box(sm)
                });
            },
        );
    }
    group.finish();
}

fn benchmark_complete_swap_lifecycle(c: &mut Criterion) {
    c.bench_function("complete_swap_lifecycle", |b| {
        b.iter(|| {
            let mut sm = AtomicSwapStateMachine::new();
            let initiator = Address::new([1u8; 20]);
            let participant = Address::new([2u8; 20]);
            let secret = HTLC::generate_secret();
            
            let swap_id = sm.initialize(
                initiator,
                participant,
                1000,
                2,
                &secret,
                1000,
            ).unwrap();
            
            sm.lock_chain_a(swap_id).unwrap();
            sm.lock_chain_b(swap_id).unwrap();
            sm.complete(swap_id, &secret, 500).unwrap();
            
            black_box(sm)
        });
    });
}

fn benchmark_concurrent_swaps(c: &mut Criterion) {
    let mut group = c.benchmark_group("concurrent_swaps");
    
    for concurrent_count in [10, 50, 100].iter() {
        group.throughput(Throughput::Elements(*concurrent_count as u64));
        group.bench_with_input(
            BenchmarkId::new("concurrent_swaps", concurrent_count),
            concurrent_count,
            |b, &concurrent_count| {
                b.iter(|| {
                    let mut sm = AtomicSwapStateMachine::new();
                    let initiator = Address::new([1u8; 20]);
                    let participant = Address::new([2u8; 20]);
                    
                    let swap_ids: Vec<_> = (0..concurrent_count)
                        .map(|i| {
                            let secret = HTLC::generate_secret();
                            sm.initialize(
                                initiator.clone(),
                                participant.clone(),
                                1000,
                                2,
                                &secret,
                                1000 + i,
                            ).unwrap()
                        })
                        .collect();
                    
                    for swap_id in swap_ids {
                        sm.lock_chain_a(swap_id).unwrap();
                        sm.lock_chain_b(swap_id).unwrap();
                    }
                    
                    black_box(sm)
                });
            },
        );
    }
    group.finish();
}

fn benchmark_timelock_operations(c: &mut Criterion) {
    c.bench_function("timelock_calculation", |b| {
        b.iter(|| {
            black_box(HTLC::calculate_safe_timelock(1000, 10))
        });
    });
    
    c.bench_function("timelock_expiry_check", |b| {
        b.iter(|| {
            black_box(HTLC::is_expired(1001, 1000))
        });
    });
}

criterion_group!(
    benches,
    benchmark_secret_generation,
    benchmark_secret_hashing,
    benchmark_secret_verification,
    benchmark_swap_state_transitions,
    benchmark_complete_swap_lifecycle,
    benchmark_concurrent_swaps,
    benchmark_timelock_operations
);
criterion_main!(benches);
