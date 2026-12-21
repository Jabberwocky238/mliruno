//! `riscv.sh3add`：SH3ADD（Zba 扩展），`sh3add rd, rs1, rs2`。

use mlircontext::ValueId;

use super::reg::Gpr;
use crate::mlir;

/// SH3ADD：rs1 左移 3 位后相加
#[mlir::op(
    "riscv.sh3add",
    format = "$rs1 `,` $rs2 attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`sh3add` $rd `,` $rs1 `,` $rs2",
    mcfmt = "0010000 rs2:5 rs1:5 110 rd:5 0110011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Sh3add {
    /// 源寄存器 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 源寄存器 rs2
    #[dtype(reg = Gpr)]
    pub rs2: ValueId,
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: Gpr,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+zba -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Sh3add>(&[
            ("sh3add a0, a1, a2", 0x20C5_E533),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Sh3add>(&["sh3add a0, a1", "sh3add a0, a1, 3"]);
    }
}
