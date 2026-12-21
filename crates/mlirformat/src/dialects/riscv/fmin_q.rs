//! `riscv.fmin_q`：FMIN.Q（Q 扩展），`fmin.q rd, rs1, rs2`。

use mlircontext::ValueId;

use super::reg::Fpr;
use crate::mlir;

/// FMIN.Q：四精度取小
#[mlir::op(
    "riscv.fmin_q",
    format = "$rs1 `,` $rs2 attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`fmin.q` $rd `,` $rs1 `,` $rs2",
    mcfmt = "0010111 rs2:5 rs1:5 000 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FminQ {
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

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+q,+zfa -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<FminQ>(&[
            ("fmin.q fa0, fa1, fa2", 0x2EC5_8553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FminQ>(&["fmin.q fa0, fa1, fa2, rne"]);
    }
}
