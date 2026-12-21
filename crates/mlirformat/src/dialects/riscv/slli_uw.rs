//! `riscv.slli_uw`：SLLI.UW（Zba 扩展），`slli.uw rd, rs1, shamt`。

use mlircontext::ValueId;

use super::reg::Gpr;
use crate::{UImm, mlir};

/// SLLI.UW：低 32 位零扩展后左移立即数
#[mlir::op(
    "riscv.slli_uw",
    format = "$rs1 `,` $shamt attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`slli.uw` $rd `,` $rs1 `,` $shamt",
    mcfmt = "000010 shamt:6 rs1:5 001 rd:5 0011011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct SlliUw {
    /// 源寄存器 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: Gpr,
    /// 移位量 / 位号
    pub shamt: UImm<6>,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+zba -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<SlliUw>(&[
            ("slli.uw a0, a1, 63", 0x0BF5_951B),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<SlliUw>(&["slli.uw a0, a1, 64", "slli.uw a0, a1, a2"]);
    }
}
