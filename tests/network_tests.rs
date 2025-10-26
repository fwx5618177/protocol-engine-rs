use protocol_rust::network::types::{PeerId, PeerInfo, Address, ConnectionState};
use protocol_rust::network::{KademliaDHT, ConnectionPool};

// ============ Kademlia DHT Tests ============

#[test]
fn test_bucket_index_calculation() {
    let local_id = PeerId::new([0u8; 20]);
    let dht = KademliaDHT::new(local_id);

    // 测试不同的对等节点
    let mut peer1 = [0u8; 20];
    peer1[0] = 0x01; // 最高位设置为 1
    let peer_id1 = PeerId::new(peer1);

    let bucket_idx1 = dht.get_bucket_index(&peer_id1);
    assert_eq!(bucket_idx1, 0); // 最高位在位置 127

    // 测试另一个不同的对等节点
    let local_id2 = PeerId::new([0u8; 20]);
    let dht2 = KademliaDHT::new(local_id2);
    let peer_count = dht2.peer_count();
    assert_eq!(peer_count, 0);
}

#[test]
fn test_add_remove_peer() {
    let local_id = PeerId::new([0u8; 20]);
    let mut dht = KademliaDHT::new(local_id);

    let peer = PeerInfo {
        peer_id: PeerId::new({
            let mut arr = [0u8; 20];
            arr[0] = 0x80;
            arr
        }),
        address: Address::new("127.0.0.1", 8000),
    };

    assert!(dht.add_peer(peer.clone()));
    assert_eq!(dht.peer_count(), 1);

    dht.remove_peer(&peer.peer_id);
    assert_eq!(dht.peer_count(), 0);
}

#[test]
fn test_find_closest_nodes() {
    let local_id = PeerId::new([0u8; 20]);
    let mut dht = KademliaDHT::new(local_id);

    // 添加多个节点
    for i in 0..10 {
        let mut arr = [0u8; 20];
        arr[0] = i;
        let peer = PeerInfo {
            peer_id: PeerId::new(arr),
            address: Address::new("127.0.0.1", 8000 + i as u16),
        };
        dht.add_peer(peer);
    }

    let target = PeerId::new({
        let mut arr = [0u8; 20];
        arr[0] = 5;
        arr
    });

    let closest = dht.find_closest_nodes(&target, 5);
    assert_eq!(closest.len(), 5);
}

// ============ Connection Pool Tests ============

#[tokio::test]
async fn test_add_connection() {
    let pool = ConnectionPool::new();
    let peer_id = PeerId::new([1u8; 20]);

    assert!(pool.add_connection(peer_id).await.is_ok());
    assert_eq!(pool.connection_count().await, 1);
}

#[tokio::test]
async fn test_max_connections() {
    let pool = ConnectionPool::with_capacity(2);

    let peer1 = PeerId::new([1u8; 20]);
    let peer2 = PeerId::new([2u8; 20]);
    let peer3 = PeerId::new([3u8; 20]);

    assert!(pool.add_connection(peer1).await.is_ok());
    assert!(pool.add_connection(peer2).await.is_ok());
    assert!(pool.add_connection(peer3).await.is_err());
}

#[tokio::test]
async fn test_connection_state() {
    let pool = ConnectionPool::new();
    let peer_id = PeerId::new([1u8; 20]);

    pool.add_connection(peer_id).await.unwrap();
    assert_eq!(pool.get_state(&peer_id).await, Some(ConnectionState::Connecting));

    pool.set_state(&peer_id, ConnectionState::Connected).await;
    assert_eq!(pool.get_state(&peer_id).await, Some(ConnectionState::Connected));
}
