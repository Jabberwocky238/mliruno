use core::fmt;

/// 三种模式共用的解析错误。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct ParseError {
    /// 出错位置：文本模式为字节偏移，MC 模式为字节下标。
    offset: usize,
    message: String,
}

impl ParseError {
    pub fn new(offset: usize, message: impl Into<String>) -> Self {
        Self { offset, message: message.into() }
    }

    pub fn offset(&self) -> usize {
        self.offset
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for ParseError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        write!(f, "{}: {}", self.offset, self.message)
    }
}

impl core::error::Error for ParseError {}

/// MC / 汇编模式的打印错误：一条指令编不出来（寄存器未分配、位宽不一致、立即数越界等）。
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct PrintError {
    message: String,
}

impl PrintError {
    pub fn new(message: impl Into<String>) -> Self {
        Self { message: message.into() }
    }

    pub fn message(&self) -> &str {
        &self.message
    }
}

impl fmt::Display for PrintError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(&self.message)
    }
}

impl core::error::Error for PrintError {}
