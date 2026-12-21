//! `riscv.binv`：BINV（Zbs 扩展），`binv rd, rs1, rs2`。

use mlircontext::ValueId;

use super::reg::Gpr;
use crate::mlir;

/// BINV：翻转第 rs2 位
#[mlir::op(
    "riscv.binv",
    format = "$rs1 `,` $rs2 attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`binv` $rd `,` $rs1 `,` $rs2",
    mcfmt = "0110100 rs2:5 rs1:5 001 rd:5 0110011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Binv {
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
        check_asm_mc::<Binv>(&[
            ("binv a0, a1, a2", 0x68C5_9533),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Binv>(&["binv a0, a1", "binv a0, a1, 3"]);
    }
}
