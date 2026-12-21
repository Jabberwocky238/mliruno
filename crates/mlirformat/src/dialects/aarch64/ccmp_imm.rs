//! `aarch64.ccmp_imm`：CCMP (immediate)，`ccmp <Rn>, #imm5, #nzcv, <cond>`。

use mlircontext::ValueId;

use super::common::Cond;
use super::reg::{Gpr, Nzcv};
use crate::{UImm, mlir};

/// CCMP (immediate)
#[mlir::op(
    "aarch64.ccmp_imm",
    format = "$rn `,` $flags `[` `imm` `=` $imm5 `,` `nzcv` `=` $nzcv `,` `cond` `=` $cond `]` (`wide` $wide^)? attr-dict `:` type($rn) `,` type($flags) `->` type($out)",
    asmfmt = "`ccmp` $rn `,` `#` $imm5 `,` `#` $nzcv `,` $cond",
    mcfmt = "{wide,rn.wide}:1 1 1 11010010 imm5:5 cond:4 1 0 rn:5 0 nzcv:4",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct CcmpImm {
    /// 64 位比较（sf）
    pub wide: bool,
    /// 比较的 Rn（编号 31 为零寄存器）
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 比较的 5 位无符号立即数
    pub imm5: UImm<5>,
    /// 读入的旧条件标志
    #[dtype(reg = Nzcv)]
    pub flags: ValueId,
    /// 写出的新条件标志
    #[dtype]
    pub out: Nzcv,
    /// 条件不成立时设的标志
    pub nzcv: UImm<4>,
    /// 条件
    pub cond: Cond,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<CcmpImm>(&[("ccmp w2, #31, #0, eq", 0x7A5F_0840)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<CcmpImm>(&["ccmp x0, #32, #0, eq", "ccmp x0, #1, #16, eq"]);
    }
}
