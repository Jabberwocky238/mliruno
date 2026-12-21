//! `riscv.orc_b`：ORC.B（Zbb 扩展），`orc.b rd, rs1`。

use mlircontext::ValueId;

use super::reg::Gpr;
use crate::mlir;

/// ORC.B：按字节或合并（非零字节置全 1）
#[mlir::op(
    "riscv.orc_b",
    format = "$rs1 attr-dict `:` type($rs1) `->` type($rd)",
    asmfmt = "`orc.b` $rd `,` $rs1",
    mcfmt = "0010100 00111 rs1:5 101 rd:5 0010011",
    traits(NoMemoryEffect)
)]
#[derive(PartialEq)]
pub struct OrcB {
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
        check_asm_mc::<OrcB>(&[
            ("orc.b a0, a1", 0x2875_D513),
        ]);
    }

    #[test]
    fn rejects() {
        rejects_asm::<OrcB>(&["orc.b a0", "orc.b a0, a1, a2"]);
    }
}
