//! `riscv.rev8`：REV8（Zbb 扩展），`rev8 rd, rs1`。

use mlircontext::ValueId;

use super::reg::Gpr;
use crate::mlir;

/// REV8：字节逆序
#[mlir::op(
    "riscv.rev8",
    format = "$rs1 attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`rev8` $rd `,` $rs1",
    mcfmt = "0110101 11000 rs1:5 101 rd:5 0010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Rev8 {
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
        check_asm_mc::<Rev8>(&[
            ("rev8 a0, a1", 0x6B85_D513),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Rev8>(&["rev8 a0", "rev8 a0, a1, a2"]);
    }
}
