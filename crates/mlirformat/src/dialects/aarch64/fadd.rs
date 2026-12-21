//! `aarch64.fadd`：FADD，`fadd <Rd>, <Rn>, <Rm>`（标量 h / s / d）。

use mlircontext::ValueId;

use super::reg::FloatReg;
use crate::mlir;

/// FADD：浮点加
#[mlir::op(
    "aarch64.fadd",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`fadd` $rd `,` $rn `,` $rm",
    mcfmt = "00011110 {rd.size,rn.size,rm.size}:2 1 rm:5 0010 10 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Fadd {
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
        check_asm_mc::<Fadd>(&[
            ("fadd s0, s1, s2", 0x1E22_2820),
            ("fadd d3, d4, d5", 0x1E65_2883),
            ("fadd h0, h1, h2", 0x1EE2_2820),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Fadd>(&["fadd s0, s1, d2", "fadd b0, b1, b2", "fadd q0, q1, q2", "fadd x0, x1, x2"]);
    }
}
