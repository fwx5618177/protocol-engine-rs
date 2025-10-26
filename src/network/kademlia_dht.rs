use crate::network::types::{PeerId, PeerInfo};

/// Kademlia DHT 实现
/// 
/// 核心算法：
/// - 按 XOR 距离分桶存储
/// - 20 个桶（对应 256 位整数）
/// - 每桶最多 K=20 个节点
pub struct KademliaDHT {
    local_id: PeerId,
    buckets: Vec<Vec<PeerInfo>>,
    k: usize,
}

impl KademliaDHT {
    pub const BUCKET_COUNT: usize = 160; // 20字节 * 8位
    pub const K: usize = 20; // 每个桶的最大节点数

    pub fn new(local_id: PeerId) -> Self {
        Self {
            local_id,
            buckets: vec![Vec::with_capacity(Self::K); Self::BUCKET_COUNT],
            k: Self::K,
        }
    }

    /// 获取节点应该存储的桶索引
    pub fn get_bucket_index(&self, peer_id: &PeerId) -> usize {
        let distance = self.local_id.distance(peer_id);
        
        if distance == 0 {
            return 0;
        }
        
        // 找到最高有效位
        let msb = 127 - distance.leading_zeros() as usize;
        std::cmp::min(msb, Self::BUCKET_COUNT - 1)
    }

    /// 添加或更新节点
    pub fn add_peer(&mut self, peer_info: PeerInfo) -> bool {
        let bucket_idx = self.get_bucket_index(&peer_info.peer_id);
        let bucket = &mut self.buckets[bucket_idx];

        // 检查节点是否已存在
        if let Some(pos) = bucket.iter().position(|p| p.peer_id == peer_info.peer_id) {
            bucket.remove(pos);
        }

        // 如果桶未满，直接添加
        if bucket.len() < self.k {
            bucket.push(peer_info);
            return true;
        }

        // 桶满，不添加新节点（实际实现可能替换最旧的）
        false
    }

    /// 删除节点
    pub fn remove_peer(&mut self, peer_id: &PeerId) {
        let bucket_idx = self.get_bucket_index(peer_id);
        let bucket = &mut self.buckets[bucket_idx];
        bucket.retain(|p| &p.peer_id != peer_id);
    }

    /// 查找最近的 K 个节点
    pub fn find_closest_nodes(&self, target_id: &PeerId, count: usize) -> Vec<PeerInfo> {
        let mut candidates = Vec::new();

        // 收集所有节点并排序
        for bucket in &self.buckets {
            candidates.extend(bucket.clone());
        }

        // 按 XOR 距离排序
        candidates.sort_by_key(|peer| target_id.distance(&peer.peer_id));

        candidates.into_iter().take(count).collect()
    }

    /// 获取指定桶的节点
    pub fn get_bucket(&self, index: usize) -> Vec<PeerInfo> {
        if index < self.buckets.len() {
            self.buckets[index].clone()
        } else {
            Vec::new()
        }
    }

    /// 获取本地节点 ID
    pub fn local_id(&self) -> &PeerId {
        &self.local_id
    }

    /// 获取路由表中的节点总数
    pub fn peer_count(&self) -> usize {
        self.buckets.iter().map(|b| b.len()).sum()
    }
}
