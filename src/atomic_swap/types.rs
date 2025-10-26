use serde::{Deserialize, Serialize};
use sha2::{Digest, Sha256};

/// 块编号
pub type BlockNumber = u64;

/// 金额
pub type Amount = u128;

/// SHA256 哈希值
pub type Hash256 = [u8; 32];

/// 秘密值
pub type Secret = [u8; 32];

/// 区块链地址
#[derive(Debug, Clone, PartialEq, Eq, Serialize, Deserialize)]
pub struct Address(pub [u8; 20]);

impl Address {
    pub fn new(bytes: [u8; 20]) -> Self {
        Self(bytes)
    }

    pub fn as_bytes(&self) -> &[u8; 20] {
        &self.0
    }
}

/// 交换 ID
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash, Serialize, Deserialize)]
pub struct SwapId(pub u64);

impl SwapId {
    pub fn new() -> Self {
        Self(rand::random())
    }
}

impl Default for SwapId {
    fn default() -> Self {
        Self::new()
    }
}

/// 原子交换状态
#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum SwapState {
    Initialized,
    LockedA,
    LockedB,
    Completed,
    Refunded,
    Failed,
}

/// 交换信息
#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SwapInfo {
    pub id: SwapId,
    pub initiator: Address,
    pub participant: Address,
    pub amount_a: Amount,
    pub amount_b: Amount,
    pub secret_hash: Hash256,
    pub timelock: BlockNumber,
    pub state: SwapState,
}

impl SwapInfo {
    pub fn new(
        initiator: Address,
        participant: Address,
        amount_a: Amount,
        amount_b: Amount,
        secret: &Secret,
        timelock: BlockNumber,
    ) -> Self {
        let secret_hash = Sha256::digest(secret).into();
        Self {
            id: SwapId::new(),
            initiator,
            participant,
            amount_a,
            amount_b,
            secret_hash,
            timelock,
            state: SwapState::Initialized,
        }
    }
}

/// 区块链类型
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub enum Blockchain {
    Ethereum,
    Bitcoin,
    Polygon,
    Arbitrum,
    Optimism,
}

impl Blockchain {
    pub const SUPPORTED: &'static [Blockchain] = &[
        Blockchain::Ethereum,
        Blockchain::Bitcoin,
        Blockchain::Polygon,
        Blockchain::Arbitrum,
        Blockchain::Optimism,
    ];
}
