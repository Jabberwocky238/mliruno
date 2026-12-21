//! `aarch64.fmov`：FMOV，`fmov <Rd>, <Rn>`（标量 h / s / d）。

use mlircontext::ValueId;

use super::reg::FloatReg;
use crate::mlir;

/// FMOV：浮点寄存器间复制
#[mlir::op(
    "aarch64.fmov",
    format = "$rn attr-dict `:` type($rn) `->` type($rd)",
    asmfmt = "`fmov` $rd `,` $rn",
    mcfmt = "00011110 {rd.size,rn.size}:2 1 000000 10000 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Fmov {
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
        check_asm_mc::<Fmov>(&[
            ("fmov s0, s1", 0x1E20_4020),
            ("fmov d0, d31", 0x1E60_43E0),
            ("fmov h0, h1", 0x1EE0_4020),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Fmov>(&["fmov s0, d1", "fmov q0, q1", "fmov s0"]);
    }
}
