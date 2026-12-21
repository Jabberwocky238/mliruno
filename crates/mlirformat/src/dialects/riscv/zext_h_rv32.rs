//! `riscv.zext_h_rv32`：ZEXT.H（Zbb 扩展，RV32），`zext.h rd, rs1`。

use mlircontext::ValueId;

use super::reg::Gpr;
use crate::mlir;

/// ZEXT.H（RV32）：低 16 位零扩展
#[mlir::op(
    "riscv.zext_h_rv32",
    format = "$rs1 attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`zext.h` $rd `,` $rs1",
    mcfmt = "0000100 00000 rs1:5 100 rd:5 0110011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct ZextHRv32 {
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

    /// 参考编码来自 llvm-mc -triple=riscv32 -mattr=+zbb -show-encoding
    #[test]
    fn encodings() {
        check_asm_mc::<ZextHRv32>(&[
            ("zext.h a0, a1", 0x0805_C533),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<ZextHRv32>(&["zext.h a0"]);
    }
}
