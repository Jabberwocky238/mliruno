//! `riscv.fclass_d`：FCLASS.D，`fclass.d rd, rs1`。

use mlircontext::ValueId;

use super::reg::{Fpr, Gpr};
use crate::mlir;

/// FCLASS.D：双精度分类（结果为 10 位掩码）
#[mlir::op(
    "riscv.fclass_d",
    format = "$rs1 attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`fclass.d` $rd `,` $rs1",
    mcfmt = "1110001 00000 rs1:5 001 rd:5 1010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct FclassD {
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
        check_asm_mc::<FclassD>(&[
            ("fclass.d a0, fa1", 0xE205_9553),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<FclassD>(&["fclass.d fa0, fa1"]);
    }
}
