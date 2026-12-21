//! `aarch64.fmax`：FMAX，`fmax <Rd>, <Rn>, <Rm>`（标量 h / s / d）。

use mlircontext::ValueId;

use super::reg::FloatReg;
use crate::mlir;

/// FMAX：浮点取大
#[mlir::op(
    "aarch64.fmax",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`fmax` $rd `,` $rn `,` $rm",
    mcfmt = "00011110 {rd.size,rn.size,rm.size}:2 1 rm:5 0100 10 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Fmax {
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
        check_asm_mc::<Fmax>(&[
            ("fmax s0, s1, s2", 0x1E22_4820),
            ("fmax d0, d1, d2", 0x1E62_4820),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Fmax>(&["fmax s0, s1, d2", "fmax b0, b1, b2", "fmax q0, q1, q2", "fmax x0, x1, x2"]);
    }
}
