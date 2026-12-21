//! `riscv.fmaxm_s`：FMAXM.S（Zfa 扩展），`fmaxm.s rd, rs1, rs2`。

use mlircontext::ValueId;

use super::reg::Fpr;
use crate::mlir;

/// FMAXM.S：单精度最大（有 NaN 则为 NaN）
#[mlir::op(
    "riscv.fmaxm_s",
    format = "$rs1 `,` $rs2 attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`fmaxm.s` $rd `,` $rs1 `,` $rs2",
    mcfmt = "0010100 rs2:5 rs1:5 011 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FmaxmS {
    /// 源 rs1（浮点寄存器）
    #[dtype(reg = Fpr)]
    pub rs1: ValueId,
    /// 源 rs2（浮点寄存器）
    #[dtype(reg = Fpr)]
    pub rs2: ValueId,
    /// 结果 rd 的浮点寄存器
    #[dtype]
    pub rd: Fpr,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+zfa,+zfh,+d -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FmaxmS>(&[
            ("fmaxm.s fa0, fa1, fa2", 0x28C5_B553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FmaxmS>(&["fmaxm.s fa0, fa1"]);
    }
}
