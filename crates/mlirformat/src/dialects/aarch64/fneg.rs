//! `aarch64.fneg`：FNEG，`fneg <Rd>, <Rn>`（标量 h / s / d）。

use mlircontext::ValueId;

use super::reg::FloatReg;
use crate::mlir;

/// FNEG：浮点取负
#[mlir::op(
    "aarch64.fneg",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`fneg` $rd `,` $rn",
    mcfmt = "00011110 {rd.size,rn.size}:2 1 000010 10000 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Fneg {
    /// 源 Rn
    #[dtype(reg = FloatReg)]
    pub rn: ValueId,
    /// 结果 Rd 的寄存器（宽度 h / s / d，与源同宽）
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
        check_asm_mc::<Fneg>(&[
            ("fneg s0, s1", 0x1E21_4020),
            ("fneg d0, d1", 0x1E61_4020),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Fneg>(&["fneg s0, d1", "fneg q0, q1", "fneg s0"]);
    }
}
