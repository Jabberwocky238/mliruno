//! `riscv.rolw`：ROLW（Zbb 扩展），`rolw rd, rs1, rs2`。

use mlircontext::ValueId;

use super::reg::Gpr;
use crate::mlir;

/// ROLW：低 32 位循环左移
#[mlir::op(
    "riscv.rolw",
    format = "$rs1 `,` $rs2 attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`rolw` $rd `,` $rs1 `,` $rs2",
    mcfmt = "0110000 rs2:5 rs1:5 001 rd:5 0111011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Rolw {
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
        check_asm_mc::<Rolw>(&[
            ("rolw a0, a1, a2", 0x60C5_953B),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Rolw>(&["rolw a0, a1", "rolw a0, a1, 3"]);
    }
}
