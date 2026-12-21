//! `riscv.fclass_s`：FCLASS.S，`fclass.s rd, rs1`。

use mlircontext::ValueId;

use super::reg::{Fpr, Gpr};
use crate::mlir;

/// FCLASS.S：单精度分类（结果为 10 位掩码）
#[mlir::op(
    "riscv.fclass_s",
    format = "$rs1 attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`fclass.s` $rd `,` $rs1",
    mcfmt = "1110000 00000 rs1:5 001 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FclassS {
    /// 源 rs1（浮点寄存器）
    #[dtype(reg = Fpr)]
    pub rs1: ValueId,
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
        check_asm_mc::<FclassS>(&[
            ("fclass.s a0, fa1", 0xE005_9553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FclassS>(&["fclass.s fa0, fa1"]);
    }
}
