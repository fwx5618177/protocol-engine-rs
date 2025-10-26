// 并发连接处理演示

use protocol_rust::network::NetworkServer;
use tokio::io::{AsyncReadExt, AsyncWriteExt};
use tokio::net::TcpStream;
use tokio::time::{sleep, Duration};

#[tokio::main]
async fn main() {
    println!("🚀 并发连接处理演示");
    println!("{}", "=".repeat(60));
    println!();

    // 启动服务器（在后台任务中）
    let server = NetworkServer::new(1000);
    let pool = server.connection_pool();
    
    println!("🌐 启动 TCP 服务器 (127.0.0.1:9999)...");
    println!("📊 最大并发连接数: 1000");
    println!();

    let server_handle = tokio::spawn(async move {
        if let Err(e) = server.start("127.0.0.1:9999").await {
            eprintln!("Server error: {}", e);
        }
    });

    // 等待服务器启动
    sleep(Duration::from_millis(100)).await;

    println!("🔥 演示1: 模拟并发连接");
    println!("{}", "-".repeat(60));

    // 模拟多个客户端并发连接
    let mut client_tasks = vec![];
    
    for i in 0..10 {
        let client_id = i;
        let task = tokio::spawn(async move {
            match simulate_client(client_id).await {
                Ok(_) => println!("  ✅ 客户端 {} 完成", client_id),
                Err(e) => eprintln!("  ❌ 客户端 {} 错误: {}", client_id, e),
            }
        });
        client_tasks.push(task);
    }

    // 等待所有客户端完成
    for task in client_tasks {
        let _ = task.await;
    }

    println!();
    println!("📊 演示2: 连接池状态");
    println!("{}", "-".repeat(60));

    // 等待一下让连接稳定
    sleep(Duration::from_millis(200)).await;

    let total = pool.connection_count().await;
    let active = pool.active_connections().await;

    println!("  总连接数: {}", total);
    println!("  活跃连接: {}", active);
    println!();

    println!("🎯 演示总结");
    println!("{}", "=".repeat(60));
    println!("✨ 成功演示了：");
    println!("  1. TCP 服务器启动（tokio::spawn）");
    println!("  2. 并发连接处理（每个连接独立任务）");
    println!("  3. 信号量限流（控制最大并发数）");
    println!("  4. 连接池状态管理");
    println!();
    println!("✅ 并发连接演示完成！");

    // 取消服务器任务
    server_handle.abort();
}

/// 模拟客户端连接和数据传输
async fn simulate_client(client_id: u8) -> Result<(), Box<dyn std::error::Error>> {
    // 连接到服务器
    let mut stream = TcpStream::connect("127.0.0.1:9999").await?;

    // 发送 Peer ID (模拟握手)
    let mut peer_id_bytes = [0u8; 20];
    peer_id_bytes[0] = client_id;
    stream.write_all(&peer_id_bytes).await?;

    // 发送一些数据
    let message = format!("Hello from client {}", client_id);
    stream.write_all(message.as_bytes()).await?;

    // 读取回显
    let mut buffer = vec![0u8; 1024];
    let n = stream.read(&mut buffer).await?;
    
    let response = String::from_utf8_lossy(&buffer[..n]);
    println!("  📩 客户端 {} 收到: {}", client_id, response);

    // 短暂延迟模拟真实场景
    sleep(Duration::from_millis(50)).await;

    Ok(())
}
