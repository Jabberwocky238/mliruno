//! 位宽

/// 有固定位宽的类型标记（riscv 的 `Rv32` / `Rv64` 等）
pub trait BitWide {
    /// 位数
    const BITS: u32;
}
