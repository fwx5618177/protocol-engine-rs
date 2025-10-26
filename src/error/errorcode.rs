/// 错误代码定义
/// 
/// 错误代码分层设计：
/// - 1000-1099: 网络层错误
/// - 2000-2099: 交易引擎错误  
/// - 3000-3099: 原子交换错误
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum ErrorCode {
    // 网络层错误 (1000-1099)
    ConnectionPoolFull = 1001,
    PeerNotFound = 1002,
    ChannelError = 1003,
    InvalidAddress = 1004,
    Timeout = 1005,
    AuthenticationFailed = 1006,
    InvalidMessage = 1007,
    IOError = 1008,

    // 交易引擎错误 (2000-2099)
    InvalidPrice = 2001,
    InvalidQuantity = 2002,
    OrderNotFound = 2003,
    InsufficientLiquidity = 2004,
    OrderRejected = 2005,

    // 原子交换错误 (3000-3099)
    SwapNotFound = 3001,
    DuplicateSwapId = 3002,
    InvalidStateTransition = 3003,
    InvalidSecret = 3004,
    SwapExpired = 3005,
    TimelockNotExpired = 3006,
}

impl ErrorCode {
    /// 获取错误代码对应的消息
    pub fn message(&self) -> &'static str {
        match self {
            // 网络层错误
            ErrorCode::ConnectionPoolFull => "Connection pool is full",
            ErrorCode::PeerNotFound => "Peer not found",
            ErrorCode::ChannelError => "Channel error",
            ErrorCode::InvalidAddress => "Invalid address",
            ErrorCode::Timeout => "Timeout",
            ErrorCode::AuthenticationFailed => "Authentication failed",
            ErrorCode::InvalidMessage => "Invalid message",
            ErrorCode::IOError => "IO error",

            // 交易引擎错误
            ErrorCode::InvalidPrice => "Invalid price",
            ErrorCode::InvalidQuantity => "Invalid quantity",
            ErrorCode::OrderNotFound => "Order not found",
            ErrorCode::InsufficientLiquidity => "Insufficient liquidity",
            ErrorCode::OrderRejected => "Order rejected",

            // 原子交换错误
            ErrorCode::SwapNotFound => "Swap not found",
            ErrorCode::DuplicateSwapId => "Duplicate swap ID",
            ErrorCode::InvalidStateTransition => "Invalid state transition",
            ErrorCode::InvalidSecret => "Invalid secret",
            ErrorCode::SwapExpired => "Swap expired",
            ErrorCode::TimelockNotExpired => "Timelock not expired",
        }
    }

    /// 获取错误代码的数值
    pub fn code(&self) -> u32 {
        *self as u32
    }
}
