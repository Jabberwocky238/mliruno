//! `riscv.srliw`：SRLIW，`srliw rd, rs1, shamt`。

use mlircontext::ValueId;

use super::reg::Gpr;
use crate::{UImm, mlir};

/// SRLIW：低 32 位逻辑右移立即数
#[mlir::op(
    "riscv.srliw",
    format = "$rs1 `,` $shamt attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`srliw` $rd `,` $rs1 `,` $shamt",
    mcfmt = "0000000 shamt:5 rs1:5 101 rd:5 0011011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Srliw {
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
        check_asm_mc::<Srliw>(&[
            ("srliw a0, a1, 0", 0x0005_D51B),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Srliw>(&["srliw a0, a1, 32", "srliw a0, a1, -1"]);
    }
}
