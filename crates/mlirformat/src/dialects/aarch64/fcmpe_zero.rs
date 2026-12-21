//! `aarch64.fcmpe_zero`：FCMPE，`fcmpe <Rn>, #0.0`；结果写条件标志 NZCV。

use mlircontext::ValueId;

use super::reg::FpSize;
use super::reg::{FloatReg, Nzcv};
use crate::mlir;

/// FCMPE：浮点与 0.0 比较（遇 quiet NaN 也报异常）
#[mlir::op(
    "aarch64.fcmpe_zero",
    format = "$rn `[` `size` `=` $size `]` attr-dict `:` type($rn) `->` type($nzcv)",
    asmfmt = "`fcmpe` $rn `,` `#0.0`",
    mcfmt = "00011110 {size,rn.size}:2 1 00000 001000 rn:5 11000",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FcmpeZero {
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
        check_asm_mc::<FcmpeZero>(&[
            ("fcmpe s0, #0.0", 0x1E20_2018),
            ("fcmpe d0, #0.0", 0x1E60_2018),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FcmpeZero>(&["fcmpe s0, #1.0", "fcmpe q0, #0.0"]);
    }
}
