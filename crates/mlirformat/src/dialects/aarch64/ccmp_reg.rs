//! `aarch64.ccmp_reg`：CCMP (register)，`ccmp <Rn>, <Rm>, #nzcv, <cond>`。

use mlircontext::ValueId;

use super::common::Cond;
use super::reg::{Gpr, Nzcv};
use crate::{UImm, mlir};

/// CCMP (register)
#[mlir::op(
    "aarch64.ccmp_reg",
    format = "$rn `,` $rm `,` $flags `[` `nzcv` `=` $nzcv `,` `cond` `=` $cond `]` (`wide` $wide^)? attr-dict `:` type($rn) `,` type($rm) `,` type($flags) `->` type($out)",
    asmfmt = "`ccmp` $rn `,` $rm `,` `#` $nzcv `,` $cond",
    mcfmt = "{wide,rn.wide,rm.wide}:1 1 1 11010010 rm:5 cond:4 0 0 rn:5 0 nzcv:4",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct CcmpReg {
    /// 64 位比较（sf）
    pub wide: bool,
    /// 比较的 Rn（编号 31 为零寄存器）
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 比较的 Rm（编号 31 为零寄存器）
    #[dtype(reg = Gpr)]
    pub rm: ValueId,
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
        check_asm_mc::<CcmpReg>(&[("ccmp x0, x1, #4, ne", 0xFA41_1004)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<CcmpReg>(&["ccmp x0, w1, #0, eq", "ccmp x0, x1, #0"]);
    }
}
