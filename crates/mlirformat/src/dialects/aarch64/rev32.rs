//! `aarch64.rev32`：REV32（每 32 位内字节反转），`rev32 <Rd>, <Rn>`。

use mlircontext::ValueId;

use super::reg::GprX;
use crate::mlir;

/// REV32：每 32 位内字节反转
#[mlir::op(
    "aarch64.rev32",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`rev32` $rd `,` $rn",
    mcfmt = "1 1011010110 00000 000010 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Rev32 {
    /// 操作数 Rn（编号 31 为零寄存器）
    #[dtype(reg = GprX)]
    pub rn: ValueId,
    /// 结果 Rd 的寄存器（编号 31 为零寄存器）
    #[dtype]
    pub rd: GprX,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Rev32>(&[("rev32 x8, x9", 0xDAC0_0928)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Rev32>(&["rev32 w0, w1"]);
    }
}
