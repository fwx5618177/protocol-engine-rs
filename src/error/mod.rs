//! 统一的协议错误处理模块
//!
//! 提供一致的错误处理接口，包含：
//! - ErrorCode: 错误代码枚举（1000-3099）
//! - ProtocolError: 完整的错误信息结构
//! - Result types: 各模块使用的Result类型别名

pub mod errorcode;
pub mod error;
pub mod result;

pub use errorcode::ErrorCode;
pub use error::ProtocolError;
pub use result::{ProtocolResult, NetworkResult, TradingResult, SwapResult};
