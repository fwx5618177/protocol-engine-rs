use crate::network::{ConnectionPool, PeerId, ConnectionState};
use std::sync::Arc;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::{TcpListener, TcpStream};
use tokio::sync::Semaphore;

/// P2P 网络服务器，支持高并发连接处理
pub struct NetworkServer {
    connection_pool: Arc<ConnectionPool>,
    max_concurrent: usize,
}

impl NetworkServer {
    pub fn new(max_concurrent: usize) -> Self {
        Self {
            connection_pool: Arc::new(ConnectionPool::new()),
            max_concurrent,
        }
    }

    /// 启动 TCP 服务器，接受并发连接
    pub async fn start(&self, addr: &str) -> Result<(), Box<dyn std::error::Error>> {
        let listener = TcpListener::bind(addr).await?;
        let semaphore = Arc::new(Semaphore::new(self.max_concurrent));

        println!("🌐 Network Server listening on {}", addr);
        println!("📊 Max concurrent connections: {}", self.max_concurrent);

        loop {
            let (socket, peer_addr) = listener.accept().await?;
            let pool = Arc::clone(&self.connection_pool);
            let permit = semaphore.clone().acquire_owned().await?;

            // 为每个连接 spawn 一个独立任务
            tokio::spawn(async move {
                if let Err(e) = Self::handle_connection(socket, pool).await {
                    eprintln!("❌ Error handling connection from {}: {}", peer_addr, e);
                }
                drop(permit); // 释放信号量
            });
        }
    }

    /// 处理单个连接（并发执行）
    async fn handle_connection(
        mut socket: TcpStream,
        pool: Arc<ConnectionPool>,
    ) -> Result<(), Box<dyn std::error::Error>> {
        // 读取 Peer ID (模拟握手)
        let mut peer_id_bytes = [0u8; 20];
        socket.read_exact(&mut peer_id_bytes).await?;
        let peer_id = PeerId::new(peer_id_bytes);

        // 添加到连接池
        pool.add_connection(peer_id).await.ok();
        pool.set_state(&peer_id, ConnectionState::Connected).await;

        println!("✅ New connection: {}", peer_id);

        // 处理数据传输
        let mut buffer = vec![0u8; 1024];
        loop {
            let n = socket.read(&mut buffer).await?;
            if n == 0 {
                break; // 连接关闭
            }

            // 更新连接活跃度
            pool.update_activity(&peer_id, 0, n as u64).await;

            // 回显数据（示例逻辑）
            socket.write_all(&buffer[..n]).await?;
            pool.update_activity(&peer_id, n as u64, 0).await;
        }

        // 移除连接
        pool.remove_connection(&peer_id).await;
        println!("👋 Disconnected: {}", peer_id);

        Ok(())
    }

    pub fn connection_pool(&self) -> Arc<ConnectionPool> {
        Arc::clone(&self.connection_pool)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[tokio::test]
    async fn test_server_creation() {
        let server = NetworkServer::new(100);
        assert_eq!(server.connection_pool().connection_count().await, 0);
    }
}
