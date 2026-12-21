//! `aarch64.ccmn_reg`：CCMN (register)，`ccmn <Rn>, <Rm>, #nzcv, <cond>`。

use mlircontext::ValueId;

use super::common::Cond;
use super::reg::{Gpr, Nzcv};
use crate::{UImm, mlir};

/// CCMN (register)
#[mlir::op(
    "aarch64.ccmn_reg",
    format = "$rn `,` $rm `,` $flags `[` `nzcv` `=` $nzcv `,` `cond` `=` $cond `]` (`wide` $wide^)? attr-dict `:` type($rn) `,` type($rm) `,` type($flags) `->` type($out)",
    asmfmt = "`ccmn` $rn `,` $rm `,` `#` $nzcv `,` $cond",
    mcfmt = "{wide,rn.wide,rm.wide}:1 0 1 11010010 rm:5 cond:4 0 0 rn:5 0 nzcv:4",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct CcmnReg {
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
        check_asm_mc::<CcmnReg>(&[("ccmn x3, x4, #15, gt", 0xBA44_C06F)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<CcmnReg>(&["ccmn x0, w1, #0, eq", "ccmn x0, x1, #0"]);
    }
}
