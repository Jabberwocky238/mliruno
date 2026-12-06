//! aarch64 单条指令编码的错误。

use core::fmt;

/// 一条指令编不出来的原因
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum EncodeError {
    /// 操作数还是虚拟寄存器，尚未分配
    Virtual,
    /// 同一条指令的寄存器位宽不一致（x 与 w 混用）
    WidthMismatch,
    /// 立即数超出编码范围
    ImmOutOfRange,
}

impl fmt::Display for EncodeError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            Self::Virtual => "虚拟寄存器尚未分配",
            Self::WidthMismatch => "寄存器位宽不一致",
            Self::ImmOutOfRange => "立即数超出编码范围",
        })
    }
}

impl core::error::Error for EncodeError {}
