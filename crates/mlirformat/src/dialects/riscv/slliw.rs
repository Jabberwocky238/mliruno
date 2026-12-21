//! `riscv.slliw`：SLLIW，`slliw rd, rs1, shamt`。

use mlircontext::ValueId;

use super::reg::Gpr;
use crate::{UImm, mlir};

/// SLLIW：低 32 位逻辑左移立即数
#[mlir::op(
    "riscv.slliw",
    format = "$rs1 `,` $shamt attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`slliw` $rd `,` $rs1 `,` $shamt",
    mcfmt = "0000000 shamt:5 rs1:5 001 rd:5 0011011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Slliw {
    /// 源寄存器 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: Gpr,
    /// 移位量
    pub shamt: UImm<5>,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Slliw>(&[
            ("slliw a0, a1, 31", 0x01F5_951B),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Slliw>(&["slliw a0, a1, 32", "slliw a0, a1, -1"]);
    }
}
