//! `aarch64.fcmp`：FCMP，`fcmp <Rn>, <Rm>`；结果写条件标志 NZCV。

use mlircontext::ValueId;

use super::reg::FpSize;
use super::reg::{FloatReg, Nzcv};
use crate::mlir;

/// FCMP：浮点比较
#[mlir::op(
    "aarch64.fcmp",
    format = "$rn `,` $rm `[` `size` `=` $size `]` attr-dict `:` type($rn) `,` type($rm) `->` type($nzcv)",
    asmfmt = "`fcmp` $rn `,` $rm",
    mcfmt = "00011110 {size,rn.size,rm.size}:2 1 rm:5 001000 rn:5 00000",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Fcmp {
    /// 源 Rn
    #[dtype(reg = FloatReg)]
    pub rn: ValueId,
    /// 源 Rm
    #[dtype(reg = FloatReg)]
    pub rm: ValueId,
    /// 比较宽度（h / s / d）
    pub size: FpSize,
    /// 比较结果：条件标志
    #[dtype]
    pub nzcv: Nzcv,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Fcmp>(&[
            ("fcmp s0, s1", 0x1E21_2000),
            ("fcmp h0, h1", 0x1EE1_2000),
            ("fcmp d0, d1", 0x1E61_2000),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Fcmp>(&["fcmp s0, d1", "fcmp q0, q1", "fcmp s0"]);
    }
}
