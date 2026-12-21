//! `riscv.rori`：RORI（Zbb 扩展），`rori rd, rs1, shamt`。

use mlircontext::ValueId;

use super::reg::Gpr;
use crate::{UImm, mlir};

/// RORI：循环右移立即数
#[mlir::op(
    "riscv.rori",
    format = "$rs1 `,` $shamt attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`rori` $rd `,` $rs1 `,` $shamt",
    mcfmt = "011000 shamt:6 rs1:5 101 rd:5 0010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Rori {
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

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+zbb -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Rori>(&[
            ("rori a0, a1, 63", 0x63F5_D513),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Rori>(&["rori a0, a1, 64", "rori a0, a1, a2"]);
    }
}
