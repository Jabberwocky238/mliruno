//! `aarch64.adc`：ADC（带进位加），`adc <Rd>, <Rn>, <Rm>`。

use mlircontext::ValueId;

use super::reg::Gpr;
use super::reg::Nzcv;
use crate::mlir;

/// ADC
#[mlir::op(
    "aarch64.adc",
    format = "$rn `,` $rm `,` $carry attr-dict `:` type($rn) `,` type($rm) `,` type($carry) `->` type($rd)",
    asmfmt = "`adc` $rd `,` $rn `,` $rm",
    mcfmt = "{rd.wide,rn.wide,rm.wide}:1 0 0 11010000 rm:5 000000 rn:5 rd:5",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Adc {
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
}

#[cfg(test)]
mod tests {
    use crate::dialects::aarch64::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=aarch64 -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Adc>(&[("adc x0, x1, x2", 0x9A02_0020)]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Adc>(&["adc x0, x1, w2"]);
    }
}
