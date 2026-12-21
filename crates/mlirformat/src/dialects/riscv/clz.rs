//! `riscv.clz`：CLZ（Zbb 扩展），`clz rd, rs1`。

use mlircontext::ValueId;

use super::reg::Gpr;
use crate::mlir;

/// CLZ：前导零个数
#[mlir::op(
    "riscv.clz",
    format = "$rs1 attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`clz` $rd `,` $rs1",
    mcfmt = "0110000 00000 rs1:5 001 rd:5 0010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Clz {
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
        check_asm_mc::<Clz>(&[
            ("clz a0, a1", 0x6005_9513),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Clz>(&["clz a0", "clz a0, a1, a2"]);
    }
}
