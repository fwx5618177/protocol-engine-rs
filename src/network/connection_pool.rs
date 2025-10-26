use crate::network::types::{PeerId, ConnectionState};
use std::collections::HashMap;
use std::sync::Arc;
use tokio::sync::Mutex;

/// 连接池，管理最多 15000 个并发连接
pub struct ConnectionPool {
    connections: Arc<Mutex<HashMap<PeerId, ConnectionInfo>>>,
    max_connections: usize,
}

struct ConnectionInfo {
    state: ConnectionState,
    last_activity: std::time::Instant,
    bytes_sent: u64,
    bytes_received: u64,
}

impl ConnectionPool {
    pub const DEFAULT_MAX_CONNECTIONS: usize = 15000;

    pub fn new() -> Self {
        Self::with_capacity(Self::DEFAULT_MAX_CONNECTIONS)
    }

    pub fn with_capacity(capacity: usize) -> Self {
        Self {
            connections: Arc::new(Mutex::new(HashMap::with_capacity(capacity))),
            max_connections: capacity,
        }
    }

    pub async fn add_connection(&self, peer_id: PeerId) -> Result<(), String> {
        let mut conns = self.connections.lock().await;

        if conns.len() >= self.max_connections {
            return Err(format!("Connection pool full: {}/{}", conns.len(), self.max_connections));
        }

        conns.insert(peer_id, ConnectionInfo {
            state: ConnectionState::Connecting,
            last_activity: std::time::Instant::now(),
            bytes_sent: 0,
            bytes_received: 0,
        });

        Ok(())
    }

    pub async fn remove_connection(&self, peer_id: &PeerId) -> bool {
        let mut conns = self.connections.lock().await;
        conns.remove(peer_id).is_some()
    }

    pub async fn set_state(&self, peer_id: &PeerId, state: ConnectionState) -> bool {
        let mut conns = self.connections.lock().await;
        if let Some(info) = conns.get_mut(peer_id) {
            info.state = state;
            info.last_activity = std::time::Instant::now();
            true
        } else {
            false
        }
    }

    pub async fn get_state(&self, peer_id: &PeerId) -> Option<ConnectionState> {
        let conns = self.connections.lock().await;
        conns.get(peer_id).map(|info| info.state)
    }

    pub async fn update_activity(&self, peer_id: &PeerId, bytes_sent: u64, bytes_received: u64) {
        let mut conns = self.connections.lock().await;
        if let Some(info) = conns.get_mut(peer_id) {
            info.last_activity = std::time::Instant::now();
            info.bytes_sent += bytes_sent;
            info.bytes_received += bytes_received;
        }
    }

    pub async fn connection_count(&self) -> usize {
        self.connections.lock().await.len()
    }

    pub async fn active_connections(&self) -> usize {
        let conns = self.connections.lock().await;
        conns.iter()
            .filter(|(_, info)| info.state == ConnectionState::Authenticated)
            .count()
    }

    /// 清理超时的连接（默认 30 秒）
    pub async fn cleanup_stale_connections(&self, timeout_secs: u64) {
        let mut conns = self.connections.lock().await;
        let now = std::time::Instant::now();

        conns.retain(|_, info| {
            now.duration_since(info.last_activity).as_secs() < timeout_secs
        });
    }
}

impl Default for ConnectionPool {
    fn default() -> Self {
        Self::new()
    }
}
