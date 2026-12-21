//! `riscv.feq_d`：FEQ.D，`feq.d rd, rs1, rs2`。

use mlircontext::ValueId;

use super::reg::{Fpr, Gpr};
use crate::mlir;

/// FEQ.D：双精度比较相等则置 1
#[mlir::op(
    "riscv.feq_d",
    format = "$rs1 `,` $rs2 attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`feq.d` $rd `,` $rs1 `,` $rs2",
    mcfmt = "1010001 rs2:5 rs1:5 010 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FeqD {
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
        check_asm_mc::<FeqD>(&[
            ("feq.d a0, fa1, fa2", 0xA2C5_A553),
            ("feq.d zero, ft0, ft1", 0xA210_2053),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FeqD>(&["feq.d fa0, fa1, fa2", "feq.d a0, a1, fa2"]);
    }
}
