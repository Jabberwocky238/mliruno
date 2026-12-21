//! `aarch64.fcsel`：FCSEL，浮点条件选择，`fcsel <Rd>, <Rn>, <Rm>, <cond>`。

use mlircontext::ValueId;

use super::reg::FloatReg;
use super::reg::Nzcv;
use super::common::Cond;
use crate::mlir;

/// FCSEL：浮点条件选择
#[mlir::op(
    "aarch64.fcsel",
    format = "$rn `,` $rm `,` $flags `[` `cond` `=` $cond `]` attr-dict `:` type($rn) `,` type($rm) `,` type($flags) `->` type($rd)",
    asmfmt = "`fcsel` $rd `,` $rn `,` $rm `,` $cond",
    mcfmt = "00011110 {rd.size,rn.size,rm.size}:2 1 rm:5 cond:4 11 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Fcsel {
    /// 条件成立时取的 Rn
    #[dtype(reg = FloatReg)]
    pub rn: ValueId,
    /// 条件不成立时取的 Rm
    #[dtype(reg = FloatReg)]
    pub rm: ValueId,
    /// 读入的条件标志（`!aarch64.nzcv`）
    #[dtype(reg = Nzcv)]
    pub flags: ValueId,
    /// 结果 Rd 的寄存器（宽度 h / s / d）
    #[dtype]
    pub rd: FloatReg,
    /// 条件编码 0..=15
    pub cond: Cond,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Fcsel>(&[
            ("fcsel d0, d1, d2, eq", 0x1E62_0C20),
            ("fcsel s0, s1, s2, lt", 0x1E22_BC20),
            ("fcsel h0, h1, h2, ne", 0x1EE2_1C20),
            ("fcsel d31, d30, d29, al", 0x1E7D_EFDF),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Fcsel>(&["fcsel s0, s1, d2, eq", "fcsel s0, s1, s2, xx", "fcsel q0, q1, q2, eq"]);
    }
}
