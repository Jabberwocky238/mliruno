//! `aarch64.rev16`：REV16（每 16 位内字节反转），`rev16 <Rd>, <Rn>`。

use mlircontext::ValueId;

use super::reg::Gpr;
use crate::mlir;

/// REV16：每 16 位内字节反转
#[mlir::op(
    "aarch64.rev16",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`rev16` $rd `,` $rn",
    mcfmt = "{rd.wide,rn.wide}:1 1011010110 00000 000001 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Rev16 {
    /// 操作数 Rn（编号 31 为零寄存器）
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 结果 Rd 的寄存器（编号 31 为零寄存器）
    #[dtype]
    pub rd: Gpr,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Rev16>(&[("rev16 x4, x5", 0xDAC0_04A4), ("rev16 w6, w7", 0x5AC0_04E6)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Rev16>(&["rev16 x0"]);
    }
}
