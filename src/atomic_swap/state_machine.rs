use crate::atomic_swap::types::*;
use crate::atomic_swap::HTLC;
use crate::error::{SwapResult, ProtocolError, ErrorCode};
use std::collections::HashMap;

/// 原子交换状态机
/// 
/// 状态转移：
/// Initialized -> LockedA -> LockedB -> Completed
///            \                       -> Refunded
///             -> Failed
pub struct AtomicSwapStateMachine {
    swaps: HashMap<SwapId, SwapInfo>,
}

impl AtomicSwapStateMachine {
    pub fn new() -> Self {
        Self {
            swaps: HashMap::new(),
        }
    }

    /// 初始化交换
    pub fn initialize(
        &mut self,
        initiator: Address,
        participant: Address,
        amount_a: Amount,
        amount_b: Amount,
        secret: &Secret,
        timelock: BlockNumber,
    ) -> SwapResult<SwapId> {
        let swap = SwapInfo::new(initiator, participant, amount_a, amount_b, secret, timelock);
        let swap_id = swap.id;

        if self.swaps.contains_key(&swap_id) {
            return Err(ProtocolError::new(ErrorCode::DuplicateSwapId, None));
        }

        self.swaps.insert(swap_id, swap);
        Ok(swap_id)
    }

    /// 转移到 LockedA 状态
    pub fn lock_chain_a(&mut self, swap_id: SwapId) -> SwapResult<()> {
        let swap = self.swaps.get_mut(&swap_id)
            .ok_or_else(|| ProtocolError::new(ErrorCode::SwapNotFound, None))?;

        if swap.state != SwapState::Initialized {
            return Err(ProtocolError::new(ErrorCode::InvalidStateTransition, None));
        }

        swap.state = SwapState::LockedA;
        Ok(())
    }

    /// 转移到 LockedB 状态
    pub fn lock_chain_b(&mut self, swap_id: SwapId) -> SwapResult<()> {
        let swap = self.swaps.get_mut(&swap_id)
            .ok_or_else(|| ProtocolError::new(ErrorCode::SwapNotFound, None))?;

        if swap.state != SwapState::LockedA {
            return Err(ProtocolError::new(ErrorCode::InvalidStateTransition, None));
        }

        swap.state = SwapState::LockedB;
        Ok(())
    }

    /// 完成原子交换
    pub fn complete(&mut self, swap_id: SwapId, secret: &Secret, current_block: BlockNumber) -> SwapResult<()> {
        let swap = self.swaps.get_mut(&swap_id)
            .ok_or_else(|| ProtocolError::new(ErrorCode::SwapNotFound, None))?;

        if swap.state != SwapState::LockedB {
            return Err(ProtocolError::new(ErrorCode::InvalidStateTransition, None));
        }

        if swap.secret_hash != HTLC::hash_secret(secret) {
            return Err(ProtocolError::new(ErrorCode::InvalidSecret, None));
        }

        if HTLC::is_expired(current_block, swap.timelock) {
            return Err(ProtocolError::new(ErrorCode::SwapExpired, None));
        }

        swap.state = SwapState::Completed;
        Ok(())
    }

    /// 回滚交换
    pub fn refund(
        &mut self,
        swap_id: SwapId,
        current_block: BlockNumber,
    ) -> SwapResult<()> {
        let swap = self.swaps.get_mut(&swap_id)
            .ok_or_else(|| ProtocolError::new(ErrorCode::SwapNotFound, None))?;

        // 检查是否已过期
        if current_block < swap.timelock {
            return Err(ProtocolError::new(ErrorCode::TimelockNotExpired, None));
        }

        swap.state = SwapState::Refunded;
        Ok(())
    }

    /// 获取交换信息
    pub fn get_swap(&self, swap_id: SwapId) -> Option<&SwapInfo> {
        self.swaps.get(&swap_id)
    }

    /// 获取所有交换的数量
    pub fn swap_count(&self) -> usize {
        self.swaps.len()
    }
}

impl Default for AtomicSwapStateMachine {
    fn default() -> Self {
        Self::new()
    }
}
