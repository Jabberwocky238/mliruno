//! `riscv.binvi_rv32`：BINVI（Zbs 扩展，RV32），`binvi rd, rs1, shamt`。

use mlircontext::ValueId;

use super::reg::Gpr;
use crate::{UImm, mlir};

/// BINVI（RV32）：翻转立即数指定的位
#[mlir::op(
    "riscv.binvi_rv32",
    format = "$rs1 `,` $shamt attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`binvi` $rd `,` $rs1 `,` $shamt",
    mcfmt = "0110100 shamt:5 rs1:5 001 rd:5 0010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct BinviRv32 {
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
        check_asm_mc::<BinviRv32>(&[
            ("binvi a0, a1, 31", 0x69F5_9513),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<BinviRv32>(&["binvi a0, a1, 32"]);
    }
}
