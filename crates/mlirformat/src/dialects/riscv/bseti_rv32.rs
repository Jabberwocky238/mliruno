//! `riscv.bseti_rv32`：BSETI（Zbs 扩展，RV32），`bseti rd, rs1, shamt`。

use mlircontext::ValueId;

use super::reg::Gpr;
use crate::{UImm, mlir};

/// BSETI（RV32）：置立即数指定的位
#[mlir::op(
    "riscv.bseti_rv32",
    format = "$rs1 `,` $shamt attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`bseti` $rd `,` $rs1 `,` $shamt",
    mcfmt = "0010100 shamt:5 rs1:5 001 rd:5 0010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct BsetiRv32 {
    /// 源寄存器 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
    /// 结果 rd 的寄存器
    #[dtype]
    pub rd: Gpr,
    /// 移位量 / 位号
    pub shamt: UImm<5>,
}

#[cfg(test)]
mod tests {
    use crate::dialects::riscv::test_util::{check_asm_mc, rejects_asm};
    use super::*;

    /// 参考编码来自 llvm-mc -triple=riscv32 -mattr=+zbs -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<BsetiRv32>(&[
            ("bseti a0, a1, 31", 0x29F5_9513),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<BsetiRv32>(&["bseti a0, a1, 32"]);
    }
}
