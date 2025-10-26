use crate::atomic_swap::types::*;
use sha2::{Digest, Sha256};
use rand::RngCore;

/// HTLC (Hash Time Locked Contract) 实现
pub struct HTLC;

impl HTLC {
    /// 验证秘密是否正确（常数时间比较）
    pub fn verify_secret(secret: &Secret, secret_hash: &Hash256) -> bool {
        let computed: Hash256 = Sha256::digest(secret).into();
        Self::constant_time_compare(&computed, secret_hash)
    }

    /// 常数时间比较（防止时序攻击）
    fn constant_time_compare(a: &Hash256, b: &Hash256) -> bool {
        let mut result = 0u8;
        for (x, y) in a.iter().zip(b.iter()) {
            result |= x ^ y;
        }
        result == 0
    }

    /// 验证时间锁是否过期
    pub fn is_expired(current_block: BlockNumber, timelock: BlockNumber) -> bool {
        current_block >= timelock
    }

    /// 计算安全的时间锁值（留出 10 块确认时间）
    pub fn calculate_safe_timelock(base_timelock: BlockNumber, safety_margin: u64) -> BlockNumber {
        base_timelock.saturating_sub(safety_margin)
    }

    /// 生成秘密值
    /// 使用操作系统级别的密码学级随机数生成器
    pub fn generate_secret() -> Secret {
        let mut secret = [0u8; 32];
        rand::thread_rng().fill_bytes(&mut secret);
        secret
    }

    /// 生成秘密哈希
    pub fn hash_secret(secret: &Secret) -> Hash256 {
        Sha256::digest(secret).into()
    }
}
