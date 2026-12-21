//! `riscv.minu`：MINU（Zbb 扩展），`minu rd, rs1, rs2`。

use mlircontext::ValueId;

use super::reg::Gpr;
use crate::mlir;

/// MINU：无符号最小
#[mlir::op(
    "riscv.minu",
    format = "$rs1 `,` $rs2 attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`minu` $rd `,` $rs1 `,` $rs2",
    mcfmt = "0000101 rs2:5 rs1:5 101 rd:5 0110011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Minu {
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

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+zbb -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Minu>(&[
            ("minu a0, a1, a2", 0x0AC5_D533),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Minu>(&["minu a0, a1", "minu a0, a1, 3"]);
    }
}
