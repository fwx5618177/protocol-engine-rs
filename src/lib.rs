//! Protocol Rust - 高性能协议实现
//!
//! 完整的分布式协议系统，包含 P2P 网络、跨链原子交换和高频交易引擎
//!
//! # 架构
//!
//! ```text
//! 应用层 (Application Layer)
//!   ├─ TradingEngine
//!   ├─ AtomicSwapManager
//!   └─ NetworkNode
//!         ↓
//! 协议层 (Protocol Layer)
//!   ├─ 消息类型 / 状态转移
//!   ├─ HTLC
//!   └─ 错误处理
//!         ↓
//! 网络层 (Network Layer)
//!   ├─ KademliaDHT
//!   ├─ ConnectionPool
//!   └─ PeerInfo
//!         ↓
//! 基础设施层 (Infrastructure)
//!   ├─ Tokio Runtime
//!   ├─ SkipList, LockFreeQueue
//!   └─ OrderBook
//! ```

pub mod common;
pub mod network;
pub mod atomic_swap;
pub mod trading_engine;
pub mod error;

// 应用层接口
pub use network::NetworkNode;
pub use atomic_swap::AtomicSwapManager;
pub use trading_engine::TradingEngine;

// 错误类型和常量
pub use error::{ProtocolError, ProtocolResult, NetworkResult, TradingResult, SwapResult, ErrorCode};
pub use common::{constants, network as net_constants, trading as trading_constants, swap as swap_constants};