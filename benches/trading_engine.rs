use criterion::{black_box, criterion_group, criterion_main, Criterion, BenchmarkId, Throughput};
use protocol_rust::trading_engine::*;

fn benchmark_order_processing(c: &mut Criterion) {
    let mut group = c.benchmark_group("order_processing");
    
    for batch_size in [100, 1000, 10000].iter() {
        group.throughput(Throughput::Elements(*batch_size as u64));
        group.bench_with_input(
            BenchmarkId::new("batch_orders", batch_size),
            batch_size,
            |b, &batch_size| {
                b.iter(|| {
                    let mut engine = TradingEngine::new();
                    for i in 0..batch_size {
                        let side = if i % 2 == 0 { Side::Buy } else { Side::Sell };
                        let price = 100 + (i % 10) as u64;
                        let order = Order::new(i as u64, side, price, 10, OrderType::Limit);
                        black_box(engine.order_book_mut().match_order(order));
                    }
                });
            },
        );
    }
    group.finish();
}

fn benchmark_order_matching(c: &mut Criterion) {
    c.bench_function("order_matching_single", |b| {
        b.iter(|| {
            let mut engine = TradingEngine::new();
            
            // 先添加一些卖单
            for i in 0..100 {
                let price = 100 + (i % 10);
                let order = Order::new(i, Side::Sell, price, 10, OrderType::Limit);
                engine.order_book_mut().match_order(order);
            }
            
            // 然后添加匹配的买单
            let buy_order = Order::new(999, Side::Buy, 110, 500, OrderType::Market);
            black_box(engine.order_book_mut().match_order(buy_order))
        });
    });
}

fn benchmark_memory_usage(c: &mut Criterion) {
    c.bench_function("memory_allocation", |b| {
        b.iter(|| {
            let mut engine = TradingEngine::new();
            
            // 模拟大量订单的内存分配
            for i in 0..10000 {
                let side = if i % 2 == 0 { Side::Buy } else { Side::Sell };
                let price = 100 + (i % 100) as u64;
                let order = Order::new(i as u64, side, price, 1, OrderType::Limit);
                black_box(engine.order_book_mut().match_order(order));
            }
        });
    });
}

criterion_group!(benches, benchmark_order_processing, benchmark_order_matching, benchmark_memory_usage);
criterion_main!(benches);