/// 网络层常量
pub mod network {
    /// Kademlia DHT 最大桶大小
    pub const KADEMLIA_BUCKET_SIZE: usize = 20;

    /// Kademlia DHT 最大层级数
    pub const KADEMLIA_MAX_LEVEL: usize = 160;

    /// 连接池最大连接数
    pub const CONNECTION_POOL_MAX_SIZE: usize = 15000;

    /// 连接超时时间（毫秒）
    pub const CONNECTION_TIMEOUT_MS: u64 = 5000;

    /// 心跳间隔（毫秒）
    pub const HEARTBEAT_INTERVAL_MS: u64 = 30000;
}

/// 交易引擎常量
pub mod trading {
    /// 最大订单数
    pub const MAX_ORDERS: usize = 100000;

    /// 最小价格精度（小数位数）
    pub const PRICE_PRECISION: u32 = 8;

    /// 最小数量精度（小数位数）
    pub const QUANTITY_PRECISION: u32 = 8;

    /// 跳表最大层级
    pub const SKIPLIST_MAX_LEVEL: usize = 16;

    /// 跳表概率（50%的概率晋升）
    pub const SKIPLIST_PROBABILITY: f64 = 0.5;

    /// 无锁队列的初始容量
    pub const LOCK_FREE_QUEUE_CAPACITY: usize = 10000;
}

/// 原子交换常量
pub mod swap {
    /// 默认HTLC超时块数（以太坊区块数，约24小时）
    pub const DEFAULT_HTLC_TIMEOUT_BLOCKS: u64 = 5400;

    /// 最大交换并发数
    pub const MAX_CONCURRENT_SWAPS: usize = 1000;

    /// 秘钥长度（字节）
    pub const SECRET_LENGTH: usize = 32;

    /// Hash长度（字节）
    pub const HASH_LENGTH: usize = 32;
}

/// 安全和加密常量
pub mod crypto {
    /// SHA256输出长度（字节）
    pub const SHA256_OUTPUT_LENGTH: usize = 32;

    /// 随机数长度（字节）
    pub const NONCE_LENGTH: usize = 16;
}

/// 性能相关常量
pub mod performance {
    /// 目标查询延迟（微秒）
    pub const TARGET_QUERY_LATENCY_US: u64 = 50;

    /// 目标插入延迟（微秒）
    pub const TARGET_INSERT_LATENCY_US: u64 = 100;

    /// 目标吞吐量（TPS）
    pub const TARGET_THROUGHPUT_TPS: u64 = 200000;

    /// 目标可用性（百分比）
    pub const TARGET_AVAILABILITY_PERCENT: f64 = 99.9;
}
