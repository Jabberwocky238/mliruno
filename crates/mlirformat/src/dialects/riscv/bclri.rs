//! `riscv.bclri`：BCLRI（Zbs 扩展），`bclri rd, rs1, shamt`。

use mlircontext::ValueId;

use super::reg::Gpr;
use crate::{UImm, mlir};

/// BCLRI：清立即数指定的位
#[mlir::op(
    "riscv.bclri",
    format = "$rs1 `,` $shamt attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`bclri` $rd `,` $rs1 `,` $shamt",
    mcfmt = "010010 shamt:6 rs1:5 001 rd:5 0010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Bclri {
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

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+zbs -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Bclri>(&[
            ("bclri a0, a1, 63", 0x4BF5_9513),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Bclri>(&["bclri a0, a1, 64", "bclri a0, a1, a2"]);
    }
}
