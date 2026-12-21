//! `aarch64.csel`：CSEL（条件选择），`csel <Rd>, <Rn>, <Rm>, <cond>`。

use mlircontext::ValueId;

use super::reg::Gpr;
use super::reg::Nzcv;
use super::common::Cond;
use crate::mlir;

/// CSEL：条件选择
#[mlir::op(
    "aarch64.csel",
    format = "$rn `,` $rm `,` $flags `[` `cond` `=` $cond `]` attr-dict `:` type($rn) `,` type($rm) `,` type($flags) `->` type($rd)",
    asmfmt = "`csel` $rd `,` $rn `,` $rm `,` $cond",
    mcfmt = "{rd.wide,rn.wide,rm.wide}:1 0 0 11010100 rm:5 cond:4 0 0 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Csel {
    /// 条件成立时取的 Rn（编号 31 为零寄存器）
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 条件不成立时取的 Rm（编号 31 为零寄存器），先变换
    #[dtype(reg = Gpr)]
    pub rm: ValueId,
    /// 读入的条件标志（`!aarch64.nzcv`）
    #[dtype(reg = Nzcv)]
    pub flags: ValueId,
    /// 结果 Rd 的寄存器（编号 31 为零寄存器）
    #[dtype]
    pub rd: Gpr,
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
        check_asm_mc::<Csel>(&[
            ("csel x0, x1, x2, eq", 0x9A82_0020),
            ("csel w3, w4, w5, al", 0x1A85_E083),
            ("csel x0, x1, x2, hs", 0x9A82_2020),
            ("csel x0, x1, x2, lo", 0x9A82_3020),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Csel>(&["csel x0, x1, w2, eq", "csel x0, x1, x2, xx", "csel x0, x1, x2"]);
    }
}
