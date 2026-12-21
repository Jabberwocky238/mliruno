//! `riscv.feq_s`：FEQ.S，`feq.s rd, rs1, rs2`。

use mlircontext::ValueId;

use super::reg::{Fpr, Gpr};
use crate::mlir;

/// FEQ.S：单精度比较相等则置 1
#[mlir::op(
    "riscv.feq_s",
    format = "$rs1 `,` $rs2 attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`feq.s` $rd `,` $rs1 `,` $rs2",
    mcfmt = "1010000 rs2:5 rs1:5 010 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FeqS {
    /// 源 rs1（浮点寄存器）
    #[dtype(reg = Fpr)]
    pub rs1: ValueId,
    /// 源 rs2（浮点寄存器）
    #[dtype(reg = Fpr)]
    pub rs2: ValueId,
    /// 结果 rd 的通用寄存器
    #[dtype]
    pub rd: Gpr,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m,+a,+f,+d -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FeqS>(&[
            ("feq.s a0, fa1, fa2", 0xA0C5_A553),
            ("feq.s zero, ft0, ft1", 0xA010_2053),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FeqS>(&["feq.s fa0, fa1, fa2", "feq.s a0, a1, fa2"]);
    }
}
