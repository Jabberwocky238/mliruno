//! `aarch64.fdiv`：FDIV，`fdiv <Rd>, <Rn>, <Rm>`（标量 h / s / d）。

use mlircontext::ValueId;

use super::reg::FloatReg;
use crate::mlir;

/// FDIV：浮点除
#[mlir::op(
    "aarch64.fdiv",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`fdiv` $rd `,` $rn `,` $rm",
    mcfmt = "00011110 {rd.size,rn.size,rm.size}:2 1 rm:5 0001 10 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Fdiv {
    /// 源 Rn
    #[dtype(reg = FloatReg)]
    pub rn: ValueId,
    /// 源 Rm
    #[dtype(reg = FloatReg)]
    pub rm: ValueId,
    /// 结果 Rd 的寄存器（宽度 h / s / d）
    #[dtype]
    pub rd: FloatReg,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Fdiv>(&[
            ("fdiv d0, d1, d2", 0x1E62_1820),
            ("fdiv s30, s29, s28", 0x1E3C_1BBE),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Fdiv>(&["fdiv s0, s1, d2", "fdiv b0, b1, b2", "fdiv q0, q1, q2", "fdiv x0, x1, x2"]);
    }
}
