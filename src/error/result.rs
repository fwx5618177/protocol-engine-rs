use super::error::ProtocolError;

/// 统一的Result类型，用于所有可能返回错误的操作
pub type ProtocolResult<T> = Result<T, ProtocolError>;

/// 网络层的Result类型别名
pub type NetworkResult<T> = Result<T, ProtocolError>;

/// 交易引擎的Result类型别名
pub type TradingResult<T> = Result<T, ProtocolError>;

/// 原子交换的Result类型别名
pub type SwapResult<T> = Result<T, ProtocolError>;
