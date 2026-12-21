//! `riscv.fleq_d`：FLEQ.D（Zfa 扩展），`fleq.d rd, rs1, rs2`。

use mlircontext::ValueId;

use super::reg::{Fpr, Gpr};
use crate::mlir;

/// FLEQ.D：双精度小于等于（安静比较：qNaN 不报无效）
#[mlir::op(
    "riscv.fleq_d",
    format = "$rs1 `,` $rs2 attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`fleq.d` $rd `,` $rs1 `,` $rs2",
    mcfmt = "1010001 rs2:5 rs1:5 100 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FleqD {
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
        check_asm_mc::<FleqD>(&[
            ("fleq.d a0, fa1, fa2", 0xA2C5_C553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FleqD>(&["fleq.d fa0, fa1, fa2"]);
    }
}
