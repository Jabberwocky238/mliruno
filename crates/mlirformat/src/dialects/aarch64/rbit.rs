//! `aarch64.rbit`：RBIT（位反转），`rbit <Rd>, <Rn>`。

use mlircontext::ValueId;

use super::reg::Gpr;
use crate::mlir;

/// RBIT：位反转
#[mlir::op(
    "aarch64.rbit",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`rbit` $rd `,` $rn",
    mcfmt = "{rd.wide,rn.wide}:1 1011010110 00000 000000 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Rbit {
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
        check_asm_mc::<Rbit>(&[("rbit x0, x1", 0xDAC0_0020), ("rbit w2, w3", 0x5AC0_0062)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Rbit>(&["rbit x0, w1"]);
    }
}
