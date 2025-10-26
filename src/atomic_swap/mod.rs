//! Cross-chain Atomic Swap Protocol
//! 
//! 安全的金融协议，包含：
//! - HTLC（哈希时间锁合约）
//! - 原子性保证
//! - 多链并发处理
//! - 超时和回滚机制

pub mod types;
pub mod htlc;
pub mod state_machine;

pub use types::*;
pub use htlc::HTLC;
pub use state_machine::AtomicSwapStateMachine;
pub use crate::error::{SwapResult, ProtocolError};

/// Atomic Swap 统一接口
pub struct AtomicSwapManager {
    state_machine: AtomicSwapStateMachine,
}

impl AtomicSwapManager {
    pub fn new() -> Self {
        Self {
            state_machine: AtomicSwapStateMachine::new(),
        }
    }

    pub fn state_machine(&mut self) -> &mut AtomicSwapStateMachine {
        &mut self.state_machine
    }
}

impl Default for AtomicSwapManager {
    fn default() -> Self {
        Self::new()
    }
}
