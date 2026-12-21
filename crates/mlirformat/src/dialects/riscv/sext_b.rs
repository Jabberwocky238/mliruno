//! `riscv.sext_b`：SEXT.B（Zbb 扩展），`sext.b rd, rs1`。

use mlircontext::ValueId;

use super::reg::Gpr;
use crate::mlir;

/// SEXT.B：低 8 位符号扩展
#[mlir::op(
    "riscv.sext_b",
    format = "$rs1 attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`sext.b` $rd `,` $rs1",
    mcfmt = "0110000 00100 rs1:5 001 rd:5 0010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct SextB {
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
        check_asm_mc::<SextB>(&[
            ("sext.b a0, a1", 0x6045_9513),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<SextB>(&["sext.b a0", "sext.b a0, a1, a2"]);
    }
}
