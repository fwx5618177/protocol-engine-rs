// ProtocolError 设计演示 - 实际应用场景

use protocol_rust::{ErrorCode, ProtocolError, ProtocolResult};

fn main() {
    println!("=== ProtocolError 设计演示 ===\n");

    // 场景 1: API 响应（只需要错误代码）
    println!("📡 场景 1: API 响应格式");
    println!("{}", "=".repeat(50));
    let err = ProtocolError::new(ErrorCode::OrderNotFound, None);
    let api_response = serde_json::json!({
        "success": false,
        "error_code": err.code(),
        "error_message": err.message
    });
    println!("Response: {}\n", api_response);

    // 场景 2: 用户界面错误提示（需要友好的完整信息）
    println!("🖥️  场景 2: 用户界面错误提示");
    println!("{}", "=".repeat(50));
    let err = ProtocolError::new(
        ErrorCode::InvalidPrice,
        Some("Price cannot be negative, received: -100".to_string())
    );
    println!("用户看到的消息: {}\n", err.full_message());

    // 场景 3: 系统日志记录（需要完整的错误信息链）
    println!("📝 场景 3: 系统日志记录");
    println!("{}", "=".repeat(50));
    let err = ProtocolError::new(
        ErrorCode::InsufficientLiquidity,
        Some("Available liquidity: 1000, requested: 5000".to_string())
    );
    println!("Log Entry: {} | Code: {} | Details: {:?}\n",
        err,
        err.code(),
        err.details
    );

    // 场景 4: 业务逻辑中的错误处理链
    println!("🔄 场景 4: 业务逻辑错误处理");
    println!("{}", "=".repeat(50));
    
    match place_order(Order { price: -50, quantity: 100 }) {
        Ok(_) => println!("✅ 订单成功\n"),
        Err(e) => {
            // 根据错误代码做不同处理
            match e.code() {
                2001 => println!("❌ 价格错误，请重新输入\n"),
                2002 => println!("❌ 数量错误，请重新输入\n"),
                2004 => println!("❌ 市场流动性不足，建议稍后再试\n"),
                _ => println!("❌ 未知错误: {}\n", e),
            }
        }
    }

    // 场景 5: 分布式系统中的错误序列化
    println!("🌐 场景 5: 分布式系统错误传递");
    println!("{}", "=".repeat(50));
    let err = ProtocolError::new(
        ErrorCode::InvalidSecret,
        Some("Secret hash mismatch".to_string())
    );
    println!("错误代码（用于网络传输）: {}", err.code());
    println!("错误信息（用于日志）: {}\n", err);

    // 场景 6: 多个错误的批处理
    println!("📊 场景 6: 多个错误的统计处理");
    println!("{}", "=".repeat(50));
    let errors = vec![
        ProtocolError::new(ErrorCode::PeerNotFound, None),
        ProtocolError::new(ErrorCode::Timeout, Some("3 seconds passed".to_string())),
        ProtocolError::new(ErrorCode::ConnectionPoolFull, None),
    ];
    
    for (idx, err) in errors.iter().enumerate() {
        println!("错误 #{}: [{}] {}", idx + 1, err.code(), err.message);
    }
    println!("\n错误代码分类:");
    for err in &errors {
        let category = match err.code() {
            1000..=1099 => "🔗 网络层",
            2000..=2099 => "📈 交易引擎",
            3000..=3099 => "⛓️  原子交换",
            _ => "❓ 其他",
        };
        println!("  {} - Code: {}", category, err.code());
    }
}

#[derive(Debug)]
struct Order {
    price: i32,
    quantity: i32,
}

fn place_order(order: Order) -> ProtocolResult<String> {
    // 验证价格
    if order.price <= 0 {
        return Err(ProtocolError::new(
            ErrorCode::InvalidPrice,
            Some(format!("Expected positive price, got: {}", order.price))
        ));
    }

    // 验证数量
    if order.quantity <= 0 {
        return Err(ProtocolError::new(
            ErrorCode::InvalidQuantity,
            Some(format!("Expected positive quantity, got: {}", order.quantity))
        ));
    }

    Ok(format!("Order placed: {} @ {}", order.quantity, order.price))
}
