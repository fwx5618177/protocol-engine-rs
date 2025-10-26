//! High-Frequency Trading Engine
//! 
//! 微秒级延迟的订单匹配引擎，包含：
//! - 无锁订单簿
//! - 跳表实现（逐笔订单）
//! - 对象池和内存优化
//! - SIMD 加速

pub mod types;
pub mod order_book;
pub mod skiplist;
pub mod lock_free_queue;

pub use types::*;
pub use order_book::OrderBook;
pub use skiplist::SkipList;
pub use lock_free_queue::LockFreeQueue;
pub use crate::error::{TradingResult, ProtocolError};

/// Trading Engine 统一接口
pub struct TradingEngine {
    order_book: OrderBook,
}

impl TradingEngine {
    pub fn new() -> Self {
        Self {
            order_book: OrderBook::new(),
        }
    }

    pub fn order_book(&self) -> &OrderBook {
        &self.order_book
    }

    pub fn order_book_mut(&mut self) -> &mut OrderBook {
        &mut self.order_book
    }
}

impl Default for TradingEngine {
    fn default() -> Self {
        Self::new()
    }
}
