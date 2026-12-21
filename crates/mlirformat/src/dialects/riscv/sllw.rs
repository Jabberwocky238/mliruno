//! `riscv.sllw`：SLLW，`sllw rd, rs1, rs2`。

use mlircontext::ValueId;

use super::reg::Gpr;
use crate::mlir;

/// SLLW：低 32 位逻辑左移
#[mlir::op(
    "riscv.sllw",
    format = "$rs1 `,` $rs2 attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`sllw` $rd `,` $rs1 `,` $rs2",
    mcfmt = "0000000 rs2:5 rs1:5 001 rd:5 0111011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Sllw {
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

    /// 参考编码来自 llvm-mc -triple=riscv64 -mattr=+m -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<Sllw>(&[
            ("sllw a0, a1, a2", 0x00C5_953B),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Sllw>(&["sllw a0, a1", "sllw a0, a1, 3"]);
    }
}
