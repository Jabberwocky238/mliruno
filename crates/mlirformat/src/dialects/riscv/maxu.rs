//! `riscv.maxu`：MAXU（Zbb 扩展），`maxu rd, rs1, rs2`。

use mlircontext::ValueId;

use super::reg::Gpr;
use crate::mlir;

/// MAXU：无符号最大
#[mlir::op(
    "riscv.maxu",
    format = "$rs1 `,` $rs2 attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`maxu` $rd `,` $rs1 `,` $rs2",
    mcfmt = "0000101 rs2:5 rs1:5 111 rd:5 0110011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Maxu {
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
        check_asm_mc::<Maxu>(&[
            ("maxu a0, a1, a2", 0x0AC5_F533),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Maxu>(&["maxu a0, a1", "maxu a0, a1, 3"]);
    }
}
