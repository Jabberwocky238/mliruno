//! `aarch64.sdiv`：SDIV（有符号除法），`sdiv <Rd>, <Rn>, <Rm>`。

use mlircontext::ValueId;

use super::reg::Gpr;
use crate::mlir;

/// SDIV：有符号除法
#[mlir::op(
    "aarch64.sdiv",
    format = "$rn `,` $rm attr-dict `:` type($rn) `,` type($rm) `->` type($rd)",
    asmfmt = "`sdiv` $rd `,` $rn `,` $rm",
    mcfmt = "{rd.wide,rn.wide,rm.wide}:1 0011010110 rm:5 000011 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Sdiv {
    /// 操作数 Rn（编号 31 为零寄存器）
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 操作数 Rm（编号 31 为零寄存器）
    #[dtype(reg = Gpr)]
    pub rm: ValueId,
    /// 结果 Rd 的寄存器（编号 31 为零寄存器）
    #[dtype]
    pub rd: Gpr,
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Sdiv>(&[("sdiv w3, w4, w5", 0x1AC5_0C83)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Sdiv>(&["sdiv sp, x1, x2"]);
    }
}
