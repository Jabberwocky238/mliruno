//! `aarch64.smulh`：SMULH（有符号乘取高位），`smulh <Rd>, <Rn>, <Rm>`。

use mlircontext::ValueId;

use super::reg::GprX;
use crate::mlir;

/// SMULH：有符号乘取高位
#[mlir::op(
    "aarch64.smulh",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`smulh` $rd `,` $rn `,` $rm",
    mcfmt = "1 0011011 010 rm:5 0 11111 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Smulh {
    /// 被乘数 Rn
    #[dtype(reg = GprX)]
    pub rn: ValueId,
    /// 乘数 Rm
    #[dtype(reg = GprX)]
    pub rm: ValueId,
    /// 结果 Rd 的寄存器（只有 X）
    #[dtype]
    pub rd: GprX,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Smulh>(&[("smulh x14, x15, x16", 0x9B50_7DEE)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Smulh>(&["smulh w0, w1, w2", "smulh x0, x1, x2, x3"]);
    }
}
