//! P2P Network Protocol Module
//! 
//! 分布式 P2P 网络协议，包含：
//! - Kademlia DHT 路由算法
//! - 连接池管理
//! - 并发连接处理
//! - 自适应广播
//! - BPFT 共识机制

pub mod types;
pub mod kademlia_dht;
pub mod connection_pool;
pub mod server;

pub use types::*;
pub use kademlia_dht::KademliaDHT;
pub use connection_pool::ConnectionPool;
pub use server::NetworkServer;
pub use crate::error::{NetworkResult, ProtocolError};

/// Network 模块统一接口
pub struct NetworkNode {
    dht: KademliaDHT,
    connection_pool: ConnectionPool,
}

impl NetworkNode {
    pub fn new(local_id: PeerId) -> Self {
        Self {
            dht: KademliaDHT::new(local_id),
            connection_pool: ConnectionPool::new(),
        }
    }

    pub fn dht(&self) -> &KademliaDHT {
        &self.dht
    }

    pub fn connection_pool(&self) -> &ConnectionPool {
        &self.connection_pool
    }
}
