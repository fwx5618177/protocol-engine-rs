use criterion::{black_box, criterion_group, criterion_main, Criterion, Throughput, BenchmarkId};
use protocol_rust::network::*;

fn benchmark_dht_operations(c: &mut Criterion) {
    c.bench_function("dht_add_peer", |b| {
        b.iter(|| {
            let local_id = PeerId::new([1u8; 20]);
            let mut dht = KademliaDHT::new(local_id);
            
            // 添加100个节点
            for i in 0..100 {
                let mut peer_bytes = [0u8; 20];
                peer_bytes[0] = i as u8;
                let peer = PeerId::new(peer_bytes);
                let addr = Address::new("127.0.0.1", 8000 + i as u16);
                let info = PeerInfo {
                    peer_id: peer,
                    address: addr,
                };
                black_box(dht.add_peer(info));
            }
        });
    });
}

fn benchmark_dht_routing(c: &mut Criterion) {
    let mut group = c.benchmark_group("dht_routing");
    
    // 预先构建一个有1000个节点的DHT
    let local_id = PeerId::new([1u8; 20]);
    let mut dht = KademliaDHT::new(local_id);
    
    for i in 0..1000 {
        let mut peer_bytes = [0u8; 20];
        peer_bytes[0] = (i / 256) as u8;
        peer_bytes[1] = (i % 256) as u8;
        let peer = PeerId::new(peer_bytes);
        let addr = Address::new("127.0.0.1", 8000 + (i % 1000) as u16);
        let info = PeerInfo {
            peer_id: peer,
            address: addr,
        };
        dht.add_peer(info);
    }
    
    group.bench_function("find_closest_nodes", |b| {
        b.iter(|| {
            let target = PeerId::new([42u8; 20]);
            black_box(dht.find_closest_nodes(&target, 20))
        });
    });
    
    group.finish();
}

fn benchmark_connection_pool(c: &mut Criterion) {
    let mut group = c.benchmark_group("connection_pool");
    
    for connection_count in [100, 1000, 5000].iter() {
        group.throughput(Throughput::Elements(*connection_count as u64));
        group.bench_with_input(
            BenchmarkId::new("add_connections", connection_count),
            connection_count,
            |b, &connection_count| {
                b.iter(|| {
                    let mut pool = ConnectionPool::new();
                    
                    for i in 0..connection_count {
                        let mut peer_bytes = [0u8; 20];
                        let bytes = (i as u32).to_le_bytes();
                        peer_bytes[0..4].copy_from_slice(&bytes);
                        let peer_id = PeerId::new(peer_bytes);
                        black_box(pool.add_connection(peer_id));
                    }
                });
            },
        );
    }
    group.finish();
}

fn benchmark_peer_distance(c: &mut Criterion) {
    c.bench_function("peer_distance_calculation", |b| {
        let peer1 = PeerId::new([1u8; 20]);
        let peer2 = PeerId::new([255u8; 20]);
        
        b.iter(|| {
            black_box(peer1.distance(&peer2))
        });
    });
}

criterion_group!(benches, 
    benchmark_dht_operations, 
    benchmark_dht_routing, 
    benchmark_connection_pool,
    benchmark_peer_distance
);
criterion_main!(benches);