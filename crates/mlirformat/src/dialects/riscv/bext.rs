//! `riscv.bext`：BEXT（Zbs 扩展），`bext rd, rs1, rs2`。

use mlircontext::ValueId;

use super::reg::Gpr;
use crate::mlir;

/// BEXT：取第 rs2 位
#[mlir::op(
    "riscv.bext",
    format = "$rs1 `,` $rs2 attr-dict `:` type($rs1) `,` type($rs2) `->` type($rd)",
    asmfmt = "`bext` $rd `,` $rs1 `,` $rs2",
    mcfmt = "0100100 rs2:5 rs1:5 101 rd:5 0110011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct Bext {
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
        check_asm_mc::<Bext>(&[
            ("bext a0, a1, a2", 0x48C5_D533),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<Bext>(&["bext a0, a1", "bext a0, a1, 3"]);
    }
}
