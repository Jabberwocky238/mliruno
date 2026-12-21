//! `riscv.sraiw`：SRAIW，`sraiw rd, rs1, shamt`。

use mlircontext::ValueId;

use super::reg::Gpr;
use crate::{UImm, mlir};

/// SRAIW：低 32 位算术右移立即数
#[mlir::op(
    "riscv.sraiw",
    format = "$rs1 `,` $shamt attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`sraiw` $rd `,` $rs1 `,` $shamt",
    mcfmt = "0100000 shamt:5 rs1:5 101 rd:5 0011011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Sraiw {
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
        check_asm_mc::<Sraiw>(&[
            ("sraiw a0, a1, 31", 0x41F5_D51B),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Sraiw>(&["sraiw a0, a1, 32", "sraiw a0, a1, -1"]);
    }
}
