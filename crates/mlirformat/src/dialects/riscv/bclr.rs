//! `riscv.bclr`：BCLR（Zbs 扩展），`bclr rd, rs1, rs2`。

use mlircontext::ValueId;

use super::reg::Gpr;
use crate::mlir;

/// BCLR：清第 rs2 位
#[mlir::op(
    "riscv.bclr",
    format = "$rs1 `,` $rs2 attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`bclr` $rd `,` $rs1 `,` $rs2",
    mcfmt = "0100100 rs2:5 rs1:5 001 rd:5 0110011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Bclr {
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

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+zbs -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Bclr>(&[
            ("bclr a0, a1, a2", 0x48C5_9533),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Bclr>(&["bclr a0, a1", "bclr a0, a1, 3"]);
    }
}
