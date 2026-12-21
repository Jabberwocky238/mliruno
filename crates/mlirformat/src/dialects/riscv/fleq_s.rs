//! `riscv.fleq_s`：FLEQ.S（Zfa 扩展），`fleq.s rd, rs1, rs2`。

use mlircontext::ValueId;

use super::reg::{Fpr, Gpr};
use crate::mlir;

/// FLEQ.S：单精度小于等于（安静比较：qNaN 不报无效）
#[mlir::op(
    "riscv.fleq_s",
    format = "$rs1 `,` $rs2 attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`fleq.s` $rd `,` $rs1 `,` $rs2",
    mcfmt = "1010000 rs2:5 rs1:5 100 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FleqS {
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

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+zfa,+zfh,+d -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FleqS>(&[
            ("fleq.s a0, fa1, fa2", 0xA0C5_C553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FleqS>(&["fleq.s fa0, fa1, fa2"]);
    }
}
