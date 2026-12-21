//! `aarch64.fabs`：FABS，`fabs <Rd>, <Rn>`（标量 h / s / d）。

use mlircontext::ValueId;

use super::reg::FloatReg;
use crate::mlir;

/// FABS：浮点绝对值
#[mlir::op(
    "aarch64.fabs",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`fabs` $rd `,` $rn",
    mcfmt = "00011110 {rd.size,rn.size}:2 1 000001 10000 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Fabs {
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
        check_asm_mc::<Fabs>(&[
            ("fabs d0, d1", 0x1E60_C020),
            ("fabs s0, s1", 0x1E20_C020),
            ("fabs h0, h1", 0x1EE0_C020),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Fabs>(&["fabs s0, d1", "fabs q0, q1", "fabs s0"]);
    }
}
