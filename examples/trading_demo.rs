use protocol_rust::trading_engine::{TradingEngine, Order, Side, OrderType};
use std::time::Instant;

#[tokio::main]
async fn main() -> Result<(), Box<dyn std::error::Error>> {
    println!("🚀 高频交易引擎演示");
    println!("==================\n");

    let mut engine = TradingEngine::new();
    let mut order_id = 1u64;
    let mut trade_count = 0;

    // 演示1: 基本订单处理
    println!("📊 演示1: 基本订单处理");
    println!("添加卖单...");
    for i in 1..=5 {
        let price = 100 + i;
        let order = Order::new(order_id, Side::Sell, price, 100, OrderType::Limit);
        engine.order_book_mut().match_order(order);
        println!("  卖单 {}: 价格 {}, 数量 100", order_id, price);
        order_id += 1;
    }

    println!("\n添加买单并触发匹配...");
    let buy_order = Order::new(order_id, Side::Buy, 105, 250, OrderType::Limit);
    let trades = engine.order_book_mut().match_order(buy_order);
    order_id += 1;
    trade_count += trades.len();

    for trade in &trades {
        println!("  ✅ 成交: 价格 {}, 数量 {}", trade.price, trade.quantity);
    }

    // 演示2: 批量订单处理
    println!("\n⚡ 演示2: 批量订单处理性能测试");
    
    let batch_size = 10_000;
    let start = Instant::now();

    for i in 0..batch_size {
        let side = if i % 2 == 0 { Side::Buy } else { Side::Sell };
        let price = 100 + (i % 20) as u64;
        let order = Order::new(order_id + i as u64, side, price, 10, OrderType::Limit);
        let trades = engine.order_book_mut().match_order(order);
        trade_count += trades.len();
    }

    let elapsed = start.elapsed();
    println!("处理 {} 个订单耗时: {:.2}ms", batch_size, elapsed.as_secs_f64() * 1000.0);
    println!("吞吐量: {:.0} TPS", batch_size as f64 / elapsed.as_secs_f64());
    println!("成交笔数: {}", trade_count);

    // 演示3: 市场统计
    println!("\n📈 演示3: 市场数据统计");
    let stats = engine.order_book().stats();
    
    println!("最后成交价: {}", stats.last_price);
    println!("最优买价: {:?}", stats.best_bid);
    println!("最优卖价: {:?}", stats.best_ask);
    println!("买单总量: {}", stats.bid_volume);
    println!("卖单总量: {}", stats.ask_volume);

    if let (Some(bid), Some(ask)) = (stats.best_bid, stats.best_ask) {
        if ask > bid {
            println!("买卖价差: {}", ask - bid);
        }
    }

    println!("\n✨ 演示完成！");
    Ok(())
}
