//! 输出错误

use core::fmt;

use mlirformat::PrintError;

/// 输出失败：编码出错、遇到目标不认识的 fixup、写文件出错等
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct TargetError {
    message: String,
}

impl TargetError {
    pub fn new(message: impl Into<String>) -> Self {
        Self { message: message.into() }
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for TargetError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl std::error::Error for TargetError {}

impl From<PrintError> for TargetError {
    fn from(e: PrintError) -> Self {
        Self::new(e.to_string())
    }
}

impl From<std::io::Error> for TargetError {
    fn from(e: std::io::Error) -> Self {
        Self::new(alloc::format!("写出失败：{e}"))
    }
}
