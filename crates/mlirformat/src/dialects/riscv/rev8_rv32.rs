//! `riscv.rev8_rv32`：REV8（Zbb 扩展，RV32），`rev8 rd, rs1`。

use mlircontext::ValueId;

use super::reg::Gpr;
use crate::mlir;

/// REV8（RV32）：字节逆序
#[mlir::op(
    "riscv.rev8_rv32",
    format = "$rs1 attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`rev8` $rd `,` $rs1",
    mcfmt = "0110100 11000 rs1:5 101 rd:5 0010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Rev8Rv32 {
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
        check_asm_mc::<Rev8Rv32>(&[
            ("rev8 a0, a1", 0x6985_D513),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Rev8Rv32>(&["rev8 a0"]);
    }
}
