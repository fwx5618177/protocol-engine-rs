use super::errorcode::ErrorCode;
use std::fmt;

/// 统一的协议错误类型
/// 
/// 包含错误代码、标准消息和可选的详细信息
#[derive(Debug, Clone)]
pub struct ProtocolError {
    pub code: ErrorCode,
    pub message: String,
    pub details: Option<String>,
}

impl ProtocolError {
    /// 创建新的错误
    /// 
    /// # 示例
    /// ```
    /// use protocol_rust::{ProtocolError, ErrorCode};
    /// 
    /// // 简单错误
    /// let err = ProtocolError::new(ErrorCode::SwapNotFound, None);
    /// 
    /// // 带详细信息的错误
    /// let err = ProtocolError::new(
    ///     ErrorCode::InvalidPrice,
    ///     Some("Price must be positive".to_string())
    /// );
    /// ```
    pub fn new(code: ErrorCode, details: Option<String>) -> Self {
        Self {
            code,
            message: code.message().to_string(),
            details,
        }
    }

    /// 获取错误代码（数值形式）
    pub fn code(&self) -> u32 {
        self.code.code()
    }

    /// 获取完整的错误信息（包括详情）
    pub fn full_message(&self) -> String {
        match &self.details {
            Some(details) => format!("{} ({})", self.message, details),
            None => self.message.clone(),
        }
    }
}

impl fmt::Display for ProtocolError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "[{}] {}", self.code(), self.full_message())
    }
}

impl std::error::Error for ProtocolError {}
