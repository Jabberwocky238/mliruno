//! `aarch64.fmul`：FMUL，`fmul <Rd>, <Rn>, <Rm>`（标量 h / s / d）。

use mlircontext::ValueId;

use super::reg::FloatReg;
use crate::mlir;

/// FMUL：浮点乘
#[mlir::op(
    "aarch64.fmul",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`fmul` $rd `,` $rn `,` $rm",
    mcfmt = "00011110 {rd.size,rn.size,rm.size}:2 1 rm:5 0000 10 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Fmul {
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
        check_asm_mc::<Fmul>(&[
            ("fmul s0, s1, s2", 0x1E22_0820),
            ("fmul h3, h4, h5", 0x1EE5_0883),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Fmul>(&["fmul s0, s1, d2", "fmul b0, b1, b2", "fmul q0, q1, q2", "fmul x0, x1, x2"]);
    }
}
