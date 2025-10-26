// P2P 网络协议演示

use protocol_rust::network::*;

#[tokio::main]
async fn main() {
    println!("🌐 P2P 网络协议演示");
    println!("==================\n");

    // 演示1: DHT 路由表操作
    println!("🚀 演示1: Kademlia DHT 路由表");
    println!("{}", "=".repeat(50));
    
    let local_id = PeerId::new([1u8; 20]);
    let mut dht = KademliaDHT::new(local_id);
    
    // 添加多个节点到路由表
    println!("添加 100 个节点到 DHT...");
    for i in 0..100 {
        let mut peer_bytes = [0u8; 20];
        peer_bytes[0] = (i / 256) as u8;
        peer_bytes[1] = (i % 256) as u8;
        let peer = PeerId::new(peer_bytes);
        let addr = Address::new("192.168.1.1", 8000 + i as u16);
        let info = PeerInfo {
            peer_id: peer,
            address: addr,
        };
        dht.add_peer(info);
    }
    
    println!("✅ 成功添加 100 个节点到路由表\n");
    
    // 演示2: 查找最近节点
    println!("🔍 演示2: 查找最近的节点");
    println!("{}", "=".repeat(50));
    
    let target = PeerId::new([42u8; 20]);
    let closest = dht.find_closest_nodes(&target, 10);
    
    println!("目标节点: {}", target);
    println!("找到 {} 个最近的节点:", closest.len());
    for (idx, peer_info) in closest.iter().take(5).enumerate() {
        println!("  {}. 节点 {} @ {}:{}", 
            idx + 1,
            peer_info.peer_id,
            peer_info.address.ip,
            peer_info.address.port
        );
    }
    println!();
    
    // 演示3: 连接池管理
    println!("🔗 演示3: 连接池管理");
    println!("{}", "=".repeat(50));
    
    let pool = ConnectionPool::new();
    
    // 添加连接
    println!("添加 1000 个并发连接...");
    for i in 0..1000 {
        let mut peer_bytes = [0u8; 20];
        let bytes = (i as u32).to_le_bytes();
        peer_bytes[0..4].copy_from_slice(&bytes);
        let peer_id = PeerId::new(peer_bytes);
        pool.add_connection(peer_id).await.ok();
    }
    
    println!("✅ 连接池中有 {} 个活跃连接", pool.connection_count().await);
    println!();
    
    // 演示4: 节点距离计算
    println!("📏 演示4: 节点距离计算 (XOR metric)");
    println!("{}", "=".repeat(50));
    
    let node1 = PeerId::new([0u8; 20]);
    let node2 = PeerId::new([255u8; 20]);
    let distance = node1.distance(&node2);
    
    println!("节点1: {}", node1);
    println!("节点2: {}", node2);
    println!("XOR 距离: {}", distance);
    println!();
    
    // 演示5: 完整的 P2P 网络节点
    println!("🌟 演示5: 完整的 P2P 网络节点");
    println!("{}", "=".repeat(50));
    
    let node_id = PeerId::new([99u8; 20]);
    let _network_node = NetworkNode::new(node_id);
    
    println!("✅ 创建 P2P 节点: {}", node_id);
    println!("   - DHT 路由表: 已初始化");
    println!("   - 连接池: 已初始化");
    println!("   - 网络节点: 就绪");
    println!();
    
    // 演示6: 大规模节点发现
    println!("🔥 演示6: 大规模节点发现");
    println!("{}", "=".repeat(50));
    
    let discovery_target = PeerId::new([128u8; 20]);
    let candidates = dht.find_closest_nodes(&discovery_target, 20);
    
    println!("发现目标: {}", discovery_target);
    println!("✅ 发现 {} 个候选节点", candidates.len());
    println!();
    
    // 演示总结
    println!("🎯 演示总结");
    println!("{}", "=".repeat(50));
    println!("✨ 展示了完整的 P2P 网络协议实现");
    println!("🌐 DHT 路由表: Kademlia 算法");
    println!("🔗 连接池: 支持大规模并发连接");
    println!("📏 距离计算: XOR metric");
    println!("🔍 节点发现: 高效的最近邻查找");
    println!("\n✅ 所有演示完成！");
}
