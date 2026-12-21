//! `riscv.cpopw`：CPOPW（Zbb 扩展），`cpopw rd, rs1`。

use mlircontext::ValueId;

use super::reg::Gpr;
use crate::mlir;

/// CPOPW：低 32 位的置位个数
#[mlir::op(
    "riscv.cpopw",
    format = "$rs1 attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`cpopw` $rd `,` $rs1",
    mcfmt = "0110000 00010 rs1:5 001 rd:5 0011011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Cpopw {
    /// 源寄存器 rs1
    #[dtype(reg = Gpr)]
    pub rs1: ValueId,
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
        check_asm_mc::<Cpopw>(&[
            ("cpopw a0, a1", 0x6025_951B),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Cpopw>(&["cpopw a0", "cpopw a0, a1, a2"]);
    }
}
