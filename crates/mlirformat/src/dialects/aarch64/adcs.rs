//! `aarch64.adcs`：ADCS（带进位加，设标志），`adcs <Rd>, <Rn>, <Rm>`。

use mlircontext::ValueId;

use super::reg::Gpr;
use super::reg::Nzcv;
use crate::mlir;

/// ADCS
#[mlir::op(
    "aarch64.adcs",
    format = "$rn `,` $rm `,` $carry attr-dict `:` type($rn) `,` type($rm) `,` type($carry) `->` type($rd) `,` type($nzcv)",
    asmfmt = "`adcs` $rd `,` $rn `,` $rm",
    mcfmt = "{rd.wide,rn.wide,rm.wide}:1 0 1 11010000 rm:5 000000 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Adcs {
    /// 操作数 Rn（编号 31 为零寄存器）
    #[dtype(reg = Gpr)]
    pub rn: ValueId,
    /// 操作数 Rm（编号 31 为零寄存器）
    #[dtype(reg = Gpr)]
    pub rm: ValueId,
    /// 读入的条件标志（取进位 C）
    #[dtype(reg = Nzcv)]
    pub carry: ValueId,
    /// 结果 Rd 的寄存器（编号 31 为零寄存器）
    #[dtype]
    pub rd: Gpr,
    /// 条件标志结果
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
        check_asm_mc::<Adcs>(&[("adcs w3, w4, w5", 0x3A05_0083)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Adcs>(&["adcs sp, x1, x2"]);
    }
}
