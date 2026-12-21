//! `aarch64.fcmp_zero`：FCMP，`fcmp <Rn>, #0.0`；结果写条件标志 NZCV。

use mlircontext::ValueId;

use super::reg::FpSize;
use super::reg::{FloatReg, Nzcv};
use crate::mlir;

/// FCMP：浮点与 0.0 比较
#[mlir::op(
    "aarch64.fcmp_zero",
    format = "$rn `[` `size` `=` $size `]` attr-dict `:` type($rn) `->` type($nzcv)",
    asmfmt = "`fcmp` $rn `,` `#0.0`",
    mcfmt = "00011110 {size,rn.size}:2 1 00000 001000 rn:5 01000",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FcmpZero {
    /// 源 Rn
    #[dtype(reg = FloatReg)]
    pub rn: ValueId,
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
        check_asm_mc::<FcmpZero>(&[
            ("fcmp d0, #0.0", 0x1E60_2008),
            ("fcmp s0, #0.0", 0x1E20_2008),
            ("fcmp h0, #0.0", 0x1EE0_2008),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FcmpZero>(&["fcmp s0, #1.0", "fcmp q0, #0.0"]);
    }
}
